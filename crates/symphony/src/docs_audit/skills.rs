//! Claude loads skills through links; the project's own files live in `.agents/skills`.

use std::path::Path;

/// Report real copies, broken links and links outside the project's skills. Do not follow a
/// skill link to walk its files, and never move or replace the project's own entries.
pub(super) fn audit(root: &Path, errors: &mut Vec<String>) {
    const FOLDER: &str = ".claude/skills";
    let folder = root.join(FOLDER);
    let metadata = match folder.symlink_metadata() {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
        Err(error) => {
            errors.push(format!("{FOLDER}: cannot inspect skills: {error}"));
            return;
        }
    };
    let expected = match root.canonicalize() {
        Ok(root) => root.join(".agents/skills"),
        Err(error) => {
            errors.push(format!("{FOLDER}: cannot resolve project folder: {error}"));
            return;
        }
    };
    let linked_inside = |path: &Path| {
        path.is_dir()
            && path
                .canonicalize()
                .is_ok_and(|target| target.starts_with(&expected))
    };
    // A link of the whole folder exposes real skill directories stored in .agents/skills.
    // Its children still need validation: a child link can be broken or point outside it.
    let linked_folder = metadata.is_symlink() && linked_inside(&folder);
    if !metadata.is_dir() && !linked_folder {
        errors.push(format!(
            "{FOLDER}: must be a folder of links into .agents/skills, or a link to that folder"
        ));
        return;
    }
    let entries = match std::fs::read_dir(&folder)
        .and_then(|entries| entries.collect::<std::io::Result<Vec<_>>>())
    {
        Ok(mut entries) => {
            symphony_board::order::sort_by(&mut entries, &|a, b| a.file_name().cmp(&b.file_name()));
            entries
        }
        Err(error) => {
            errors.push(format!("{FOLDER}: cannot read skills: {error}"));
            return;
        }
    };
    for entry in entries {
        let rel = format!("{FOLDER}/{}", entry.file_name().to_string_lossy());
        match entry.file_type() {
            Ok(kind)
                if (kind.is_symlink() || (linked_folder && kind.is_dir()))
                    && linked_inside(&entry.path()) => {}
            Ok(_) => errors.push(format!(
                "{rel}: keep skill files in the project's .agents/skills and put only links to those folders here"
            )),
            Err(error) => errors.push(format!("{rel}: cannot inspect skill: {error}")),
        }
    }
}

#[cfg(test)]
#[path = "skills_tests.rs"]
mod tests;
