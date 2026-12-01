//! Every shipped skill's front matter is YAML a strict reader takes. Claude Code and Codex read it
//! leniently, but an Agent Skills reader that parses it as YAML, as Pi does, lists no skill it
//! refuses, so a description holding an unquoted `: ` loads in the first two and is missing in the
//! third (docs/engineering/analysis/pi-as-a-board-agent.md, "A skill as the prompt").
//!
//! No YAML crate is in the workspace, so this reads the one shape the skills are written in: a
//! first line `---`, then one `key: value` line for each key up to the next `---`, each value a
//! scalar on its line, plain, single-quoted or double-quoted. What it accepts is YAML; what it
//! refuses, valid YAML or not, a skill does not write, so a new shape is taken here first. It names
//! the skill by its folder (`name`) and says what it is for (`description`).

use std::collections::BTreeSet;
use symphony::init::Shipped;

/// Where the shipped skills' sources are, from the workspace's root.
const SKILLS: &str = "crates/symphony/shipped/skills";

/// What may not start a plain value: YAML's indicators, each of which opens something else (a
/// flow collection, a comment, an anchor, an alias, a tag, a block scalar, a quoted scalar, a
/// directive) or is reserved.
const INDICATORS: &str = ",[]{}#&*!|>'\"%@`";

/// The `key: value` pairs of the front matter `text` opens with, each value as a strict reader
/// reads it, or the first thing such a reader refuses, by its line.
fn front_matter(text: &str) -> Result<Vec<(String, String)>, String> {
    let mut lines = text.lines().zip(1..);
    if lines.next().map(|(line, _)| line) != Some("---") {
        return Err("line 1 is not `---`, which opens the front matter".into());
    }
    let mut pairs: Vec<(String, String)> = Vec::new();
    for (line, number) in lines {
        if line == "---" {
            return Ok(pairs);
        }
        if line.trim().is_empty() || line.starts_with('#') {
            continue; // a blank line or a comment
        }
        let (key, rest) = line.split_once(':').unwrap_or((line, ""));
        let shaped = key.starts_with(|c: char| c.is_ascii_alphabetic())
            && key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "_-".contains(c));
        if !shaped {
            return Err(format!(
                "line {number}: not one `key: value` line, the key a word at the line's start"
            ));
        }
        let value = match rest.strip_prefix([' ', '\t']).map(str::trim) {
            Some(value) if !value.is_empty() => value,
            _ => {
                return Err(format!(
                    "line {number}: `{key}:` is not followed by a space and its value on its line"
                ));
            }
        };
        if pairs.iter().any(|(had, _)| had == key) {
            return Err(format!("line {number}: `{key}` is given twice"));
        }
        let value = scalar(value).map_err(|why| format!("line {number}, `{key}`: {why}"))?;
        pairs.push((key.to_string(), value));
    }
    Err("no `---` line closes the front matter".into())
}

/// The text the one-line scalar `value` (trimmed, not empty) is, or why a strict reader refuses it.
fn scalar(value: &str) -> Result<String, String> {
    let (text, after) = if let Some(inner) = value.strip_prefix('"') {
        double_quoted(inner)?
    } else if let Some(inner) = value.strip_prefix('\'') {
        single_quoted(inner)?
    } else {
        return plain(value);
    };
    let after = after.trim_start();
    if !after.is_empty() {
        return Err(format!("`{after}` follows the closing quote"));
    }
    Ok(text)
}

/// The text of the double-quoted scalar whose body, after its opening quote, is `inner`, and what
/// follows its closing quote. Of YAML's escapes it reads `\"` and `\\` alone.
fn double_quoted(inner: &str) -> Result<(String, &str), String> {
    let mut text = String::new();
    let mut chars = inner.chars();
    loop {
        match chars.next() {
            None => return Err("no `\"` closes the double-quoted value on its line".into()),
            Some('"') => return Ok((text, chars.as_str())),
            Some('\\') => match chars.next() {
                Some(c @ ('"' | '\\')) => text.push(c),
                other => {
                    let other = other.map(String::from).unwrap_or_default();
                    return Err(format!(
                        "`\\{other}` is an escape this check does not read: of a double-quoted \
                         value's escapes it reads `\\\"` and `\\\\`"
                    ));
                }
            },
            Some(c) => text.push(c),
        }
    }
}

/// The text of the single-quoted scalar whose body, after its opening quote, is `inner`, and what
/// follows its closing quote: a quote inside it is written twice.
fn single_quoted(inner: &str) -> Result<(String, &str), String> {
    let mut text = String::new();
    let mut chars = inner.chars();
    loop {
        match chars.next() {
            None => return Err("no `'` closes the single-quoted value on its line".into()),
            Some('\'') if chars.as_str().starts_with('\'') => {
                chars.next();
                text.push('\'');
            }
            Some('\'') => return Ok((text, chars.as_str())),
            Some(c) => text.push(c),
        }
    }
}

/// The text of the plain (unquoted) scalar `value`, or why it cannot be one: it starts with an
/// indicator, or holds a `:` that starts a mapping or a `#` that starts a comment.
fn plain(value: &str) -> Result<String, String> {
    const QUOTE: &str = "quote the value: \"…\"";
    let blank = |c: Option<char>| c.is_none_or(|c| c == ' ' || c == '\t');
    let mut chars = value.chars();
    let first = chars.next();
    let starts = first.is_some_and(|c| INDICATORS.contains(c))
        || (first.is_some_and(|c| "-?:".contains(c)) && blank(chars.next()));
    if starts {
        return Err(format!(
            "an unquoted value cannot start with `{}`: {QUOTE}",
            first.unwrap_or_default()
        ));
    }
    for (at, c) in value.char_indices() {
        let next = value[at + c.len_utf8()..].chars().next();
        if c == ':' && blank(next) {
            return Err(format!(
                "an unquoted `:` before a space or the line's end starts a mapping, which a \
                 strict reader refuses: {QUOTE}"
            ));
        }
        if c == '#' && value[..at].ends_with([' ', '\t']) {
            return Err(format!(
                "an unquoted `#` after a space starts a comment, so the words from it are \
                 dropped: {QUOTE}"
            ));
        }
    }
    Ok(value.to_string())
}

/// What a strict reader refuses in the `SKILL.md` `text` of the skill in the folder `folder`: its
/// front matter's YAML, or a `name` other than its folder's, or a `description` missing or empty.
fn refused(folder: &str, text: &str) -> Option<String> {
    let pairs = match front_matter(text) {
        Ok(pairs) => pairs,
        Err(why) => return Some(why),
    };
    let value = |key: &str| {
        pairs
            .iter()
            .find(|(had, _)| had == key)
            .map(|(_, value)| value.as_str())
    };
    if value("name") != Some(folder) {
        return Some(format!("its `name` is not its folder's, `{folder}`"));
    }
    if value("description").is_none_or(|text| text.trim().is_empty()) {
        return Some("it has no `description`, which says what the skill is for".into());
    }
    None
}

#[test]
fn every_shipped_skills_front_matter_is_yaml_a_strict_reader_takes() {
    let shipped = Shipped::builtin();
    let names: BTreeSet<&str> = shipped
        .skills
        .iter()
        .map(|skill| skill.name.as_str())
        .collect();
    assert!(names.contains("work"), "the built-in skills: {names:?}");
    let refusals: Vec<String> = shipped
        .skills
        .iter()
        .filter_map(|skill| {
            let page = skill.files.iter().find(|(path, _)| path == "SKILL.md");
            let why = match page {
                Some((_, text)) => refused(&skill.name, text)?,
                None => "it has no SKILL.md".into(),
            };
            Some(format!("{SKILLS}/{}/SKILL.md: {why}", skill.name))
        })
        .collect();
    assert!(refusals.is_empty(), "{}", refusals.join("\n"));
}

/// A `SKILL.md` of the skill `work` whose front matter's description line is `description`.
fn page(description: &str) -> String {
    format!("---\nname: work\n{description}\n---\n\n# Work\n")
}

#[test]
fn a_quoted_value_reads_as_its_words_and_a_plain_one_as_written() {
    let words = "Do one task, a stage at a time: start, build and finish. A reviewer's is not.";
    for line in [
        format!("description: \"{words}\""),
        format!("description: '{}'", words.replace('\'', "''")),
        format!("description:   \"{words}\"   "),
    ] {
        let pairs = front_matter(&page(&line)).unwrap();
        let want = [("name", "work"), ("description", words)]
            .map(|(key, value)| (key.to_string(), value.to_string()));
        assert_eq!(pairs, want, "{line}");
    }
    let read = |line: &str| front_matter(&page(line)).map(|pairs| pairs[1].1.clone());
    assert_eq!(
        read(r#"description: "A \"quoted\" word and a \\ backslash.""#),
        Ok(r#"A "quoted" word and a \ backslash."#.into())
    );
    assert_eq!(read("description: 'It''s'"), Ok("It's".into()));
    // In a plain value a `:` or a `#` with no space at the side that matters, a quote or a dash
    // past its first character, and `-` before a word are all text.
    for plain in [
        "Trigger on /work SLUG or $work SLUG.",
        "See RULES.md:12, issue#4 and a 'quoted' \"word\" - or `code`.",
        "-flag first, at 10:30 and a URL https://example.com",
    ] {
        assert_eq!(read(&format!("description: {plain}")), Ok(plain.into()));
    }
    // A blank line and a comment line are passed over.
    let text = "---\n# The skill's front matter.\nname: work\n\ndescription: Words.\n---\n";
    assert_eq!(refused("work", text), None);
}

#[test]
fn an_unquoted_colon_or_hash_or_indicator_is_refused_with_its_line() {
    let refusal = |line: &str| front_matter(&page(line)).unwrap_err();
    for line in [
        "description: Do one task, a stage at a time: start, build and finish.",
        "description: Ends with a colon:",
        "description: A tab after a colon:\tthen words.",
    ] {
        let why = refusal(line);
        assert!(why.starts_with("line 3, `description`: "), "{why}");
        assert!(why.contains("starts a mapping"), "{why}");
        assert!(why.contains("quote the value"), "{why}");
    }
    for line in [
        "description: Found on the thread #26944.",
        "description: Found on the thread\t#26944.",
    ] {
        assert!(refusal(line).contains("starts a comment"), "{line}");
    }
    for (line, first) in [
        ("description: [a list]", '['),
        ("description: *alias", '*'),
        ("description: &anchor words", '&'),
        ("description: !tag words", '!'),
        ("description: | block", '|'),
        ("description: > folded", '>'),
        ("description: %directive", '%'),
        ("description: @reserved", '@'),
        ("description: `code` first", '`'),
        ("description: - a sequence", '-'),
        ("description: ? a key", '?'),
        ("description: : a value", ':'),
    ] {
        let why = refusal(line);
        assert!(
            why.contains(&format!("cannot start with `{first}`")),
            "{line}: {why}"
        );
    }
}

#[test]
fn a_quoted_value_left_open_followed_or_escaped_beyond_two_escapes_is_refused() {
    let refusal = |line: &str| front_matter(&page(line)).unwrap_err();
    for (line, why) in [
        ("description: \"Open", "no `\"` closes"),
        (r#"description: "Closed by an escape\""#, "no `\"` closes"),
        ("description: 'Open", "no `'` closes"),
        ("description: 'It''s", "no `'` closes"),
        (
            "description: \"Words\" and more",
            "`and more` follows the closing quote",
        ),
        ("description: 'Words' # a comment", "`# a comment` follows"),
        (
            r#"description: "A \n newline""#,
            "`\\n` is an escape this check does not read",
        ),
        (
            r#"description: "A trailing \"#,
            "`\\` is an escape this check does not read",
        ),
    ] {
        let refusal = refusal(line);
        assert!(refusal.contains(why), "{line}: {refusal}");
    }
}

#[test]
fn a_front_matter_misshapen_or_naming_the_skill_wrongly_is_refused() {
    let refuses = |text: &str, why: &str| {
        let refusal = refused("work", text);
        assert!(
            refusal
                .as_deref()
                .is_some_and(|refusal| refusal.contains(why)),
            "{text:?}: {refusal:?}"
        );
    };
    refuses("# Work\n", "line 1 is not `---`");
    refuses("", "line 1 is not `---`");
    refuses(" ---\nname: work\n---\n", "line 1 is not `---`");
    refuses(
        "---\nname: work\ndescription: Words.\n",
        "no `---` line closes",
    );
    refuses("---\n", "no `---` line closes");
    // A value on a line of its own, a nested key, a key that is not one word, and no value.
    refuses(
        "---\nname: work\ndescription:\n  Words.\n---\n",
        "line 3: `description:` is not followed by a space and its value",
    );
    refuses(
        "---\nname: work\ndescription: Words.\n  more: x\n---\n",
        "line 4: not one",
    );
    refuses(
        "---\nname: work\n\"description\": Words.\n---\n",
        "line 3: not one",
    );
    refuses(
        "---\nname: work\n-description: Words.\n---\n",
        "line 3: not one",
    );
    refuses(
        "---\nname: work\ndescription Words.\n---\n",
        "line 3: not one",
    );
    refuses(
        "---\nname: work\ndescription:Words.\n---\n",
        "line 3: `description:` is not",
    );
    refuses(
        "---\nname: work\ndescription: Words.\nname: work\n---\n",
        "line 4: `name` is given twice",
    );
    // What the skill must say.
    refuses(
        "---\nname: tasks\ndescription: Words.\n---\n",
        "not its folder's, `work`",
    );
    refuses(
        "---\ndescription: Words.\n---\n",
        "not its folder's, `work`",
    );
    refuses("---\nname: work\n---\n", "no `description`");
    refuses(
        "---\nname: work\ndescription: \"  \"\n---\n",
        "no `description`",
    );
    assert_eq!(
        refused("work", "---\nname: work\ndescription: Words.\n---\n"),
        None
    );
}
