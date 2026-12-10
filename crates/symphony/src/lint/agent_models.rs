//! Compare agent definitions with the role models shipped in the same checkout.

use std::collections::BTreeSet;
use std::path::Path;

use symphony_board::launch::Defaults;
use symphony_board::launch::defaults::ROLES;

/// A top-level, single-line field. Model IDs and role names may be bare or quoted,
/// with an optional trailing comment. Nested fields and Markdown body text are not settings.
fn field<'a>(frontmatter: &[&'a str], key: &str) -> Option<&'a str> {
    let value = frontmatter.iter().find_map(|line| {
        line.strip_prefix(key)
            .and_then(|rest| rest.trim_start().strip_prefix(':'))
            .map(str::trim)
    })?;
    let value = match value.as_bytes().first()? {
        b'\'' | b'"' => {
            let (value, rest) = value[1..].split_once(value.chars().next()?)?;
            let rest = rest.trim_start();
            if !rest.is_empty() && !rest.starts_with('#') {
                return None;
            }
            value
        }
        b'#' | b'|' | b'>' | b'[' | b'{' => return None,
        _ => value
            .split_once(" #")
            .or_else(|| value.split_once("\t#"))
            .map_or(value, |(value, _)| value.trim_end()),
    };
    (!value.is_empty() && !value.contains(char::is_whitespace)).then_some(value)
}

pub(super) fn findings(root: &Path) -> Vec<String> {
    let manifest = root.join(crate::project::FILE);
    let Ok(text) = std::fs::read_to_string(&manifest) else {
        return Vec::new();
    };
    let Ok(defaults) = Defaults::parse(&manifest.display().to_string(), &text) else {
        return Vec::new();
    };
    let Ok(root) = root.canonicalize() else {
        return Vec::new();
    };
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();
    for dir in [".agents/agents", ".claude/agents"] {
        let Ok(entries) = root.join(dir).read_dir() else {
            continue;
        };
        let mut entries: Vec<_> = entries.flatten().collect();
        symphony_board::order::sort_by_key(&mut entries, &std::fs::DirEntry::file_name);
        for entry in entries {
            let name = entry.file_name();
            let name = Path::new(&name);
            if name.extension().and_then(|ext| ext.to_str()) != Some("md") {
                continue;
            }
            let Ok(path) = entry.path().canonicalize() else {
                continue;
            };
            if !path.starts_with(&root) || !path.is_file() {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let lines: Vec<_> = text.lines().collect();
            let Some(end) = crate::edit::frontmatter_end(&lines) else {
                continue;
            };
            let frontmatter = &lines[1..end];
            let stem = name.file_stem().and_then(|stem| stem.to_str());
            let Some(role) = field(frontmatter, "name")
                .filter(|name| ROLES.contains(name))
                .or(stem.filter(|stem| ROLES.contains(stem)))
            else {
                continue;
            };
            let (Some(model), Some(expected)) =
                (field(frontmatter, "model"), defaults.models.of(role))
            else {
                continue;
            };
            let mismatch = if model == "inherit" {
                defaults
                    .models
                    .of("orchestrator")
                    .filter(|parent| *parent != expected)
            } else {
                (model != expected).then_some(model)
            };
            if let Some(resolved) = mismatch
                && seen.insert((path, role.to_owned()))
            {
                let via = if model == "inherit" {
                    format!(" (inherits {resolved:?} from [agents.models] orchestrator)")
                } else {
                    String::new()
                };
                found.push(format!(
                    "{dir}/{}: model {model:?}{via} differs from [agents.models] {role} = {expected:?}",
                    name.display()
                ));
            }
        }
    }
    found
}
