//! Every shipped skill's front matter is YAML a strict reader takes. Claude Code and Codex read it
//! leniently, but a reader that parses it as YAML, as Pi does, lists no skill it refuses, and an
//! unquoted `: ` in a value is a nested mapping there
//! (docs/engineering/analysis/pi-as-a-board-agent.md, "A skill as the prompt"). No YAML crate is in
//! the workspace, so this holds the two forms a value is written in: double-quoted, with each `"`
//! inside it escaped, or plain, with no `: ` and no `:` at its end.

use symphony::init::Shipped;

/// Why a strict reader refuses the value of the front-matter line `line`, or none.
fn refused(line: &str) -> Option<&'static str> {
    let value = line.split_once(": ")?.1.trim();
    let Some(inner) = value.strip_prefix('"') else {
        let colon = value.contains(": ") || value.ends_with(':');
        return colon.then_some("an unquoted `: ` starts a mapping: quote the value with `\"`");
    };
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => _ = chars.next(),
            '"' if chars.as_str().is_empty() => return None,
            '"' => return Some("a `\"` inside the quoted value is not escaped as `\\\"`"),
            _ => {}
        }
    }
    Some("no `\"` closes the quoted value")
}

#[test]
fn every_shipped_skills_front_matter_quotes_a_value_that_holds_a_colon() {
    let shipped = Shipped::builtin();
    let refusals: Vec<String> = shipped
        .skills
        .iter()
        .flat_map(|skill| {
            let (_, text) = skill
                .files
                .iter()
                .find(|(path, _)| path == "SKILL.md")
                .unwrap();
            let lines = text.lines().skip(1).take_while(|line| *line != "---");
            lines.zip(2..).filter_map(move |(line, number)| {
                let why = refused(line)?;
                let name = &skill.name;
                Some(format!(
                    "crates/symphony/shipped/skills/{name}/SKILL.md:{number}: {why}"
                ))
            })
        })
        .collect();
    assert!(refusals.is_empty(), "{}", refusals.join("\n"));
}

#[test]
fn an_unquoted_colon_is_refused_and_its_quoted_form_passes() {
    let words = "Do one task from the board by its description alone, a stage at a time: start";
    assert!(refused(&format!("description: {words}")).is_some());
    assert_eq!(refused(&format!("description: \"{words}\"")), None);
    assert_eq!(refused(r#"description: "A \"quoted\" word""#), None);
    assert!(refused(r#"description: "A "quoted" word""#).is_some());
    assert!(refused("description: Ends with a colon:").is_some());
}
