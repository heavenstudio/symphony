//! Use the same entrypoint walk and route resolution as the document reader. Watch checks use
//! file identity and change time, including atomic saves whose size and timestamp are retained.

use sha2::{Digest, Sha256};
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use symphony::project::Project;

pub(super) fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub(super) struct Page {
    pub path: String,
    pub title: String,
    pub text: String,
    pub digest: String,
    pub key: String,
}

pub(super) fn output_folder(root: &Path, project: &Project) -> Result<PathBuf, String> {
    let dir = root.join(project.artifact("document-graph"));
    let make = |path: &Path| -> Result<(), String> {
        let existing = path
            .ancestors()
            .find(|p| p.exists())
            .ok_or("no artifact parent")?;
        if !existing
            .canonicalize()
            .map_err(|e| e.to_string())?
            .starts_with(root)
        {
            return Err("document graph artifacts must be inside this checkout".into());
        }
        fs::create_dir_all(path).map_err(|e| e.to_string())
    };
    make(&dir)?;
    Ok(dir)
}

fn files(root: &Path, project: &Project) -> Vec<(String, PathBuf)> {
    let common = symphony_board::git::common_dir(root)
        .ok()
        .and_then(|path| path.canonicalize().ok());
    project
        .shown(root)
        .into_iter()
        .filter_map(|(entry, file)| {
            let inside = entry.inside_folder(&file)?;
            if !entry.page(inside) {
                return None;
            }
            let route = entry.route(inside);
            let target = symphony::docview::target(root, &route, true).ok()?;
            if common.as_ref().is_some_and(|dir| target.starts_with(dir))
                || target
                    .components()
                    .any(|component| component.as_os_str().eq_ignore_ascii_case(".git"))
            {
                return None;
            }
            Some((route, target))
        })
        .collect()
}

pub(super) fn pages(root: &Path, project: &Project) -> Result<Vec<Page>, String> {
    files(root, project)
        .into_iter()
        .map(|(path, file)| {
            let bytes = fs::read(&file).map_err(|e| format!("{path}: {e}"))?;
            let digest = sha256(&bytes);
            let text = String::from_utf8(bytes).map_err(|e| format!("{path}: {e}"))?;
            let title = symphony::tree::title(&file);
            let key = sha256(format!("{digest}\0{title}").as_bytes());
            Ok(Page {
                path,
                title,
                text,
                digest,
                key,
            })
        })
        .collect()
}

type Stamp = (String, u64, u64, i64, i64);
pub(super) fn stamps(root: &Path) -> Result<Vec<Stamp>, String> {
    let project = Project::of(root);
    let mut stamps = files(root, &project)
        .into_iter()
        .map(|(route, path)| {
            let m = fs::metadata(path).map_err(|e| e.to_string())?;
            Ok((route, m.ino(), m.len(), m.ctime(), m.ctime_nsec()))
        })
        .collect::<Result<Vec<_>, String>>()?;
    stamps.push((project.artifact("document-graph"), 0, 0, 0, 0));
    Ok(stamps)
}
