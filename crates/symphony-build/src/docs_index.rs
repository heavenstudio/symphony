//! Incremental semantic indexing for a checkout's served Markdown. The graph reader sees an
//! atomic route/hash manifest and derived relationships. The model's reusable vectors live in a
//! separate cache. No vector or Markdown content is included in the graph response.

mod model;
mod source;
#[cfg(test)]
mod tests;
mod topics;
mod watch;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use symphony::project::Project;

pub(super) const USAGE: &str =
    "usage: symphony-build docs-index [--watch] [--folders] [--root ROOT]";
pub(super) const HELP: &str = "Index the documents visible in ROOT (default: the current checkout).\n\
    --watch keeps the index current when documents change; interrupt it to stop.\n\
    --folders prints each topic's distribution across the current folders.\n";

#[derive(Debug)]
struct IndexedDocument {
    path: String,
    title: String,
    vector: Vec<f32>,
}
#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct Topic {
    id: String,
    title: String,
    paths: Vec<String>,
}
#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct Similar {
    source: String,
    target: String,
    score: f32,
}

#[derive(Serialize, Deserialize, Default)]
struct Cache {
    model: String,
    vectors: BTreeMap<String, Vec<f32>>,
}

#[derive(Serialize, Deserialize, PartialEq)]
struct Index {
    version: u32,
    // Bump when topic clustering or neighbor selection changes; the vectors can still be reused.
    #[serde(default)]
    grouping_version: u32,
    model: String,
    documents: BTreeMap<String, String>,
    topics: Vec<Topic>,
    similar: Vec<Similar>,
}

fn stored<T: serde::de::DeserializeOwned>(path: &Path) -> io::Result<Option<T>> {
    match File::open(path) {
        Ok(file) => Ok(serde_json::from_reader(io::BufReader::new(file)).ok()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn publish(path: &Path, data: &impl Serialize) -> io::Result<()> {
    // Replace the directory entry itself. Never follow an existing index or cache symlink.
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    let write = || {
        let mut file = File::options().write(true).create_new(true).open(&temp)?;
        let mut buffer = io::BufWriter::new(&mut file);
        serde_json::to_writer(&mut buffer, data)?;
        buffer.flush()?;
        drop(buffer);
        file.sync_all()?;
        fs::rename(&temp, path)
    };
    let result = write();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

struct Update {
    index: Index,
    embedded: usize,
    removed: usize,
    changed: bool,
}

fn update(
    root: &Path,
    model: &str,
    encode: impl FnOnce(&[(String, String)]) -> Result<Vec<Vec<f32>>, String>,
) -> Result<Update, String> {
    let project = Project::of(root);
    let folder = source::output_folder(root, &project)?;
    let lock = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(folder.join("index.lock"))
        .map_err(|e| e.to_string())?;
    let _held = symphony_board::sys::FileLock::hold(lock).map_err(|e| e.to_string())?;
    let pages = source::pages(root, &project)?;
    let index_path = folder.join("index.json");
    let cache_path = folder.join("vectors.json");
    let previous = stored::<Index>(&index_path).map_err(|e| e.to_string())?;
    let cache = stored::<Cache>(&cache_path)
        .map_err(|e| e.to_string())?
        .filter(|c| c.model == model)
        .unwrap_or_default();
    let documents: BTreeMap<_, _> = pages
        .iter()
        .map(|p| (p.path.clone(), p.digest.clone()))
        .collect();
    let mut vectors = BTreeMap::new();
    let mut new = BTreeMap::new();
    for page in &pages {
        if let Some(vector) = cache.vectors.get(&page.key).filter(|v| valid_vector(v)) {
            vectors.insert(page.key.clone(), vector.clone());
        } else {
            new.entry(page.key.clone())
                .or_insert_with(|| (page.title.clone(), page.text.clone()));
        }
    }
    if new.is_empty()
        && let Some(last) = &previous
        && last.version == 1
        && last.grouping_version == 1
        && last.model == model
        && last.documents == documents
        && cache.model == model
        && cache.vectors.len() == vectors.len()
    {
        return Ok(Update {
            index: previous.unwrap(),
            embedded: 0,
            removed: 0,
            changed: false,
        });
    }
    let embedded = new.len();
    if !new.is_empty() {
        let (keys, inputs): (Vec<_>, Vec<_>) = new.into_iter().unzip();
        let result = encode(&inputs)?;
        if result.len() != keys.len() || result.iter().any(|v| !valid_vector(v)) {
            return Err("the embedding model returned incomplete or invalid vectors".into());
        }
        vectors.extend(keys.into_iter().zip(result));
    }
    let records = pages
        .into_iter()
        .map(|page| IndexedDocument {
            vector: vectors[&page.key].clone(),
            path: page.path,
            title: page.title,
        })
        .collect::<Vec<_>>();
    let (topics, similar) = topics::organize(&records);
    let removed = previous.as_ref().map_or(0, |p| {
        p.documents
            .keys()
            .filter(|k| !documents.contains_key(*k))
            .count()
    });
    let index = Index {
        version: 1,
        grouping_version: 1,
        model: model.into(),
        documents,
        topics,
        similar,
    };
    publish(
        &cache_path,
        &Cache {
            model: model.into(),
            vectors,
        },
    )
    .map_err(|e| e.to_string())?;
    publish(&index_path, &index).map_err(|e| e.to_string())?;
    Ok(Update {
        index,
        embedded,
        removed,
        changed: true,
    })
}

fn valid_vector(vector: &[f32]) -> bool {
    vector.len() == model::DIMENSIONS
        && vector.iter().all(|v| v.is_finite())
        && (0.99..1.01).contains(&vector.iter().map(|v| v * v).sum::<f32>())
}

fn report(report: &Update, folders: bool, out: &mut dyn Write) -> io::Result<()> {
    writeln!(
        out,
        "{} documents, {} topics, {} similarity links; {} embedded, {} removed{}",
        report.index.documents.len(),
        report.index.topics.len(),
        report.index.similar.len(),
        report.embedded,
        report.removed,
        if report.changed { "" } else { " (up to date)" }
    )?;
    if folders {
        for topic in &report.index.topics {
            let mut counts = BTreeMap::new();
            for path in &topic.paths {
                *counts
                    .entry(path.rsplit_once('/').map_or(".", |(folder, _)| folder))
                    .or_insert(0) += 1;
            }
            let counts = counts
                .into_iter()
                .map(|(folder, count)| format!("{folder} ({count})"))
                .collect::<Vec<_>>();
            writeln!(out, "{} — {}", topic.title, counts.join(", "))?;
        }
    }
    Ok(())
}

pub(super) fn main(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let mut root = PathBuf::from(".");
    let mut watch = false;
    let mut folders = false;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--watch" => watch = true,
            "--folders" => folders = true,
            "--root" if let Some(dir) = args.next() => root = PathBuf::from(dir),
            _ => {
                let _ = writeln!(err, "{USAGE}");
                return 2;
            }
        }
    }
    let mut run = || -> Result<(), String> {
        let root = root.canonicalize().map_err(|e| e.to_string())?;
        let mut listener = if watch {
            Some(watch::Changes::new(&root)?)
        } else {
            None
        };
        let mut previous = None;
        loop {
            let mut step = || -> Result<_, String> {
                let next = source::stamps(&root)?;
                if previous.as_ref() != Some(&next) {
                    let result = update(&root, model::VERSION.as_str(), |inputs| {
                        model::Encoder::new()?.encode(inputs)
                    })?;
                    report(&result, folders, out).map_err(|e| e.to_string())?;
                    previous = Some(next);
                }
                Ok(())
            };
            if let Err(error) = step() {
                if !watch {
                    return Err(error);
                }
                let _ = writeln!(err, "docs-index: {error}; will retry");
            }
            let Some(changes) = listener.as_mut() else {
                return Ok(());
            };
            changes.wait(&root)?;
        }
    };
    match run() {
        Ok(()) => 0,
        Err(e) => {
            let _ = writeln!(err, "docs-index: {e}");
            1
        }
    }
}
