//! The document graph is read only when requested, outside the normal reader and tree caches.
//! Its nodes come from Project::shown/target, its headings from the tree reader, and its links
//! from the Markdown renderer and typed reader's resolver. Only links between served nodes are
//! retained. All served collections remain available for cross-area neighborhoods; the client
//! starts within the folder whose reader opened it. The caller applies its metadata boundary.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::Deserialize;
use sha2::{Digest, Sha256};
use symphony_api::{
    DocumentGraph, DocumentGraphEdge, DocumentGraphNode, DocumentSimilarity, DocumentTopic,
};
use symphony_board::lock::Recovered as _;

/// Read the served Markdown pages of this checkout, rejecting an unavailable starting route.
/// `visible` is the serving host's file visibility check, after resolving links on disk.
pub fn read(
    root: &Path,
    start: &str,
    visible: impl Fn(&Path) -> bool,
) -> Result<DocumentGraph, String> {
    Cache::default().read(root, start, visible)
}

#[derive(PartialEq, Eq)]
struct Key {
    hashes: BTreeMap<String, String>,
    paths: Vec<String>,
    stamps: Vec<(String, crate::text::FileStamp)>,
}

struct Kept {
    key: Key,
    graph: Arc<DocumentGraph>,
}

/// The host owns one cache. Its checkout entries keep authored data only: visibility, raw hashes
/// and all wiki/card resolver dependencies are checked anew before reuse. Rendering holds no
/// cache lock, and the semantic index is joined afresh even when the authored graph is unchanged.
#[derive(Default)]
pub struct Cache {
    checkouts: Mutex<BTreeMap<PathBuf, Kept>>,
}

impl Cache {
    /// [`read`] with reuse of unchanged authored documents in each canonical checkout.
    pub fn read(
        &self,
        root: &Path,
        start: &str,
        visible: impl Fn(&Path) -> bool,
    ) -> Result<DocumentGraph, String> {
        let (project, pages, key) = scan(root, start, &visible)?;
        let checkout = root.canonicalize().map_err(|why| why.to_string())?;
        let kept = self
            .checkouts
            .lock()
            .recover()
            .get(&checkout)
            .filter(|kept| kept.key == key)
            .map(|kept| Arc::clone(&kept.graph));
        let authored = kept.unwrap_or_else(|| {
            let graph = Arc::new(authored(root, pages));
            self.checkouts.lock().recover().insert(
                checkout,
                Kept {
                    key: Key {
                        hashes: key.hashes.clone(),
                        paths: key.paths.clone(),
                        stamps: key.stamps.clone(),
                    },
                    graph: Arc::clone(&graph),
                },
            );
            graph
        });
        let mut graph = (*authored).clone();
        join_index(root, &project, &key.hashes, &visible, &mut graph);
        Ok(graph)
    }
}

type Pages = BTreeMap<String, String>;

fn scan(
    root: &Path,
    start: &str,
    visible: &impl Fn(&Path) -> bool,
) -> Result<(Arc<crate::project::Project>, Pages, Key), String> {
    let target = super::target(root, start, false)?;
    if !visible(&target) {
        return Err("not found: no such document collection".into());
    }
    let project = crate::project::Project::of(root);
    let mut pages = BTreeMap::new();
    let mut hashes = BTreeMap::new();
    let paths = crate::render::doc_paths(root);
    let mut stamps = Vec::new();
    for route in &paths {
        let Ok(path) = super::target(root, route, true) else {
            continue;
        };
        stamps.push((
            route.clone(),
            crate::text::FileStamp::read(&path).map_err(|why| why.to_string())?,
        ));
        // The shell's Markdown document routes end in lowercase .md. Other file extensions
        // may be downloadable, but must not make the graph offer a document page it cannot draw.
        if !route.ends_with(".md") || !visible(&path) {
            continue;
        }
        let bytes = std::fs::read(&path).map_err(|why| why.to_string())?;
        hashes.insert(
            route.clone(),
            Sha256::digest(&bytes)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
        );
        let text = String::from_utf8(bytes)
            .map_err(|why| why.to_string())?
            .replace("\r\n", "\n")
            .replace('\r', "\n");
        pages.insert(route.clone(), text);
    }
    Ok((
        project,
        pages,
        Key {
            hashes,
            paths,
            stamps,
        },
    ))
}

fn authored(root: &Path, pages: Pages) -> DocumentGraph {
    let render = crate::render::Render::new(root);
    let mut edges = BTreeSet::new();
    render.markdown_each(&pages, |source, markup| {
        for link in crate::blocks::document_links(&markup, source) {
            // Fragments and query parameters name the same document. Decode the URL path only
            // after splitting them, so an escaped question mark remains part of a file name.
            let target = crate::markup::normpath(&crate::markup::unquote(
                link.path.split('?').next().unwrap_or_default(),
            ));
            if target != source && pages.contains_key(&target) {
                edges.insert((source.to_string(), target));
            }
        }
    });
    DocumentGraph {
        nodes: pages
            .into_iter()
            .map(|(path, text)| DocumentGraphNode {
                title: crate::tree::first_heading(&text)
                    .map(|title| crate::tree::plain(&title))
                    .unwrap_or_else(|| path.rsplit('/').next().unwrap_or(&path).into()),
                path,
            })
            .collect(),
        edges: edges
            .into_iter()
            .map(|(source, target)| DocumentGraphEdge { source, target })
            .collect(),
        topics: Vec::new(),
        similar: Vec::new(),
    }
}

#[derive(Deserialize)]
struct Index {
    version: u32,
    documents: BTreeMap<String, String>,
    topics: Vec<DocumentTopic>,
    similar: Vec<DocumentSimilarity>,
}

/// Optional machine-local metadata contributes only at byte-identical, currently served nodes.
/// A missing, malformed or obsolete index leaves the authored graph available. Partial topics
/// are renamed from a surviving document so no hidden document's words enter a visible label.
fn join_index(
    root: &Path,
    project: &crate::project::Project,
    hashes: &BTreeMap<String, String>,
    visible: &impl Fn(&Path) -> bool,
    graph: &mut DocumentGraph,
) {
    let Ok(file) = root
        .join(project.artifact("document-graph/index.json"))
        .canonicalize()
    else {
        return;
    };
    let Ok(bound) = root.canonicalize() else {
        return;
    };
    if !file.starts_with(bound) || !visible(&file) {
        return;
    }
    let Some(index) = std::fs::read(file)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Index>(&bytes).ok())
    else {
        return;
    };
    if index.version != 1 {
        return;
    }
    let current = |path: &str| {
        hashes
            .get(path)
            .is_some_and(|hash| index.documents.get(path) == Some(hash))
    };
    let mut topic_ids = BTreeSet::new();
    for topic in index.topics {
        if topic.id.is_empty() || !topic_ids.insert(topic.id.clone()) {
            continue;
        }
        let mut paths: Vec<_> = topic
            .paths
            .iter()
            .filter(|path| current(path))
            .cloned()
            .collect();
        symphony_board::order::sort_by(&mut paths, &Ord::cmp);
        paths.dedup();
        if paths.is_empty() {
            continue;
        }
        let title = if paths.len() == topic.paths.len() {
            topic.title
        } else {
            graph
                .nodes
                .iter()
                .find(|node| paths.contains(&node.path))
                .map(|node| node.title.clone())
                .unwrap_or_default()
        };
        graph.topics.push(DocumentTopic {
            id: topic.id,
            title,
            paths,
        });
    }
    let mut pairs = BTreeSet::new();
    for link in index.similar {
        if link.source != link.target
            && current(&link.source)
            && current(&link.target)
            && link.score.is_finite()
            && (-1.0..=1.0).contains(&link.score)
            && pairs.insert((link.source.clone(), link.target.clone()))
        {
            graph.similar.push(link);
        }
    }
}

#[cfg(test)]
mod tests;
