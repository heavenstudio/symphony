//! HistoryInProseTest: documents describe the current design; why and when live in the cards and the
//! ledger.

use symphony::lint::{Finding, history_in_prose};

use crate::common::{Tree, status};

fn finding(path: &str, line: usize, word: &str) -> Finding {
    (path.to_string(), line, word.to_string())
}

fn prose_tree() -> Tree {
    let tree = Tree::new();
    tree.write(
        "docs/DECISIONS.md",
        "# D\n\nIntro naming no card.\n\n<!-- register:start -->\n- [x] **quiet-roads** — Travel is by roads.\n\
         \x20 [2026-09-24] agent — see **item-count**\n<!-- register:end -->\n",
    );
    tree.write(
        "docs/kappa/x.md",
        "# X\n\nThey travel by roads (`quiet-roads`, approved).\n\n```\nquiet-roads in a code block\n```\n\n\
         <!-- register:start -->\n- [ ] **item-count** — How many items?\n<!-- register:end -->\n",
    );
    tree.write(
        "docs/history/old.md",
        "quiet-roads was decided on a Tuesday.\n",
    );
    tree.write("docs/analysis/notes.md", "quiet-roads evidence.\n");
    tree.write("docs/kappa/analysis/deep.md", "quiet-roads evidence.\n");
    tree.write("docs/kappa/history/older.md", "quiet-roads, long ago.\n");
    tree
}

#[test]
fn a_slug_in_prose_is_reported_with_its_place() {
    let tree = prose_tree();
    assert_eq!(
        history_in_prose(&tree.root).unwrap(),
        vec![finding("docs/kappa/x.md", 3, "quiet-roads")]
    );
}

#[test]
fn a_slug_after_a_space_or_opening_a_line_is_a_mention() {
    let tree = prose_tree();
    tree.write(
        "docs/kappa/x.md",
        "# X\n\nRoads, as quiet-roads says.\nquiet-roads opens this line; quiet-roads. ends it\n",
    );
    assert_eq!(
        history_in_prose(&tree.root).unwrap(),
        vec![
            finding("docs/kappa/x.md", 3, "quiet-roads"),
            finding("docs/kappa/x.md", 4, "quiet-roads"),
            finding("docs/kappa/x.md", 4, "quiet-roads"),
        ]
    );
}

#[test]
fn registers_code_blocks_history_and_analysis_are_exempt() {
    let tree = prose_tree();
    let found = history_in_prose(&tree.root).unwrap();
    assert!(
        !found
            .iter()
            .any(|(path, _, _)| path == "docs/history/old.md")
    );
    assert!(
        !found
            .iter()
            .any(|(path, _, _)| path == "docs/analysis/notes.md")
    );
    // An area's own analyses and history are passed over as the first folder's are.
    assert!(!found.iter().any(|(path, _, _)| {
        path == "docs/kappa/analysis/deep.md" || path == "docs/kappa/history/older.md"
    }));
    assert!(!found.iter().any(|(_, line, _)| *line == 5));
}

#[test]
fn a_document_named_as_an_exempt_folder_is_judged() {
    let tree = prose_tree();
    tree.write("docs/kappa/analysis.md", "# A\n\nquiet-roads here.\n");
    tree.write("docs/kappa/history.md", "# H\n\nquiet-roads here.\n");
    let found = history_in_prose(&tree.root).unwrap();
    for path in ["docs/kappa/analysis.md", "docs/kappa/history.md"] {
        assert!(
            found.contains(&finding(path, 3, "quiet-roads")),
            "{path}: {found:?}"
        );
    }
}

/// One prose line per boundary, each with what the lint finds on it. A mention follows `(`, `[`, `*`, a
/// quote, a space or the line's start, and ends at `)`, `,`, `.`, `;`, `:` or the line's end; it never
/// follows `/`, `#`, `-` or a word character, nor runs on into `-` or a word character. Of two slugs
/// where one opens the other, the longer is the mention.
const BOUNDARIES: [(&str, &[&str]); 26] = [
    ("(quiet-roads", &["quiet-roads"]),
    ("[quiet-roads", &["quiet-roads"]),
    ("*quiet-roads", &["quiet-roads"]),
    ("\"quiet-roads", &["quiet-roads"]),
    ("'quiet-roads", &["quiet-roads"]),
    ("see quiet-roads", &["quiet-roads"]),
    ("quiet-roads opens", &["quiet-roads"]),
    ("quiet-roads)", &["quiet-roads"]),
    ("quiet-roads,", &["quiet-roads"]),
    ("quiet-roads.", &["quiet-roads"]),
    ("quiet-roads;", &["quiet-roads"]),
    ("quiet-roads:", &["quiet-roads"]),
    ("/quiet-roads", &[]),
    ("#quiet-roads", &[]),
    ("-quiet-roads", &[]),
    ("xquiet-roads", &[]),
    ("_quiet-roads", &[]),
    ("9quiet-roads", &[]),
    ("quiet-roads-", &[]),
    ("quiet-roadsx", &[]),
    ("quiet-roads_", &[]),
    ("quiet-roads9", &[]),
    ("quay-b", &["quay-b"]),
    ("quay", &["quay"]),
    // The shorter slug alone would match here too (a `.` may follow a mention): only longest first
    // finds the longer one.
    ("dock.two", &["dock.two"]),
    ("dock", &["dock"]),
];

#[test]
fn each_boundary_character_starts_or_ends_a_mention_or_does_not() {
    let tree = prose_tree();
    tree.write(
        "docs/DECISIONS.md",
        "# D\n\n<!-- register:start -->\n- [x] **quiet-roads** — Roads.\n- [ ] **quay** — q.\n\
         - [ ] **quay-b** — q.\n- [ ] **dock** — d.\n- [ ] **dock.two** — d.\n<!-- register:end -->\n",
    );
    let lines: Vec<&str> = BOUNDARIES.iter().map(|(line, _)| *line).collect();
    tree.write("docs/kappa/x.md", &format!("# X\n\n{}\n", lines.join("\n")));
    let found = history_in_prose(&tree.root).unwrap();
    for (at, (line, expected)) in BOUNDARIES.iter().enumerate() {
        let on_line: Vec<&str> = found
            .iter()
            .filter(|(path, number, _)| path == "docs/kappa/x.md" && *number == at + 3)
            .map(|(_, _, slug)| slug.as_str())
            .collect();
        assert_eq!(on_line, *expected, "in {line:?}");
    }
    assert!(
        found.iter().all(|(path, _, _)| path == "docs/kappa/x.md"),
        "{found:?}"
    );
}

#[test]
fn a_slug_inside_a_longer_word_is_not_a_mention() {
    let tree = prose_tree();
    tree.write(
        "docs/kappa/x.md",
        "# X\n\nquiet-roads-v2 and my-quiet-roads are other words.\n",
    );
    assert_eq!(history_in_prose(&tree.root).unwrap(), vec![]);
}

#[test]
fn a_heading_anchor_that_shares_a_slug_is_not_a_mention() {
    let tree = prose_tree();
    tree.write(
        "docs/kappa/x.md",
        "# X\n\nSee [roads](other.md#quiet-roads) and [[other#quiet-roads]].\n",
    );
    assert_eq!(history_in_prose(&tree.root).unwrap(), vec![]);
}

#[test]
fn the_lint_flag_fails_and_names_each_mention() {
    let tree = prose_tree();
    let (code, _, err) = status(&tree.root, &["--lint"]);
    assert_eq!(code, 1);
    assert!(err.contains("docs/kappa/x.md:3 quiet-roads"), "{err}");
}

#[test]
fn the_lint_flag_passes_on_clean_prose() {
    let tree = prose_tree();
    tree.write("docs/kappa/x.md", "# X\n\nThey travel by roads.\n");
    let (code, out, err) = status(&tree.root, &["--lint"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("✅"), "{out}");
}

/// `git ARGS…` in `root`, by no one's own git settings, asserting it succeeds.
fn git(root: &std::path::Path, args: &[&str]) {
    let done = symphony_board::sys::output(
        symphony_board::sys::Command::new("git")
            .args(["-c", "commit.gpgsign=false", "-c", "user.name=T"])
            .args(["-c", "user.email=t@example.com"])
            .args(args)
            .current_dir(root)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1"),
    )
    .unwrap();
    assert!(done.status.success(), "git {args:?}: {done:?}");
}

/// A branch off `main` that posted the card `own`, and its page as its agent left it after the
/// owner approved it: `words` on its line.
fn closed_on_a_branch(words: &str) -> Tree {
    let tree = Tree::new();
    tree.write("docs/DECISIONS.md", "# D\n");
    git(&tree.root, &["init", "-q", "-b", "main"]);
    git(&tree.root, &["add", "-A"]);
    git(&tree.root, &["commit", "-qm", "base"]);
    git(&tree.root, &["checkout", "-q", "-b", "tools/edit"]);
    let posted = "  [2026-11-01 09:00] agent — Posted.\n";
    tree.write(
        "docs/DECISIONS.md",
        &format!("# D\n\n- [ ] **own** — Posted words.\n{posted}"),
    );
    git(&tree.root, &["add", "-A"]);
    git(&tree.root, &["commit", "-qm", "post"]);
    tree.write(
        "docs/DECISIONS.md",
        &format!("# D\n\n- [x] **own** — {words}\n{posted}  [2026-11-02 10:00] owner · approved\n"),
    );
    tree
}

#[test]
fn the_lint_flag_refuses_a_closed_card_whose_words_changed_and_names_the_words_to_put_back() {
    let tree = closed_on_a_branch("Rewritten words.");
    let (code, _, err) = status(&tree.root, &["--lint"]);
    assert_eq!(code, 1, "{err}");
    assert!(
        err.contains(
            "docs/DECISIONS.md:3: card own says other words than the owner closed \
             ([2026-11-02 10:00] owner · approved); put back the words of "
        ),
        "{err}"
    );
    assert!(err.contains("✖ 1 closed card(s) say other words"), "{err}");
    // The owner's own save on the posted words passes.
    let tree = closed_on_a_branch("Posted words.");
    let (code, out, err) = status(&tree.root, &["--lint"]);
    assert_eq!(code, 0, "{err}");
    assert!(
        out.contains("each closed card the words its owner closed"),
        "{out}"
    );
}

fn model_tree() -> Tree {
    let tree = Tree::new();
    tree.write("docs/DECISIONS.md", "# D\n");
    tree.write(
        "symphony.toml",
        "[agents.models]\norchestrator = 'sonnet'\nexecutor = 'opus'\nreviewer = 'sonnet'\n",
    );
    tree
}

#[test]
fn agent_model_lint_names_each_mismatch_once() {
    let tree = model_tree();
    tree.write(
        ".agents/agents/work.md",
        "---\r\nname: 'executor'\r\nmodel: \"inherit\" # default\r\n---\r\nmodel: opus\r\n",
    );
    tree.write(".agents/agents/orchestrator.md", "---\nmodel: opus\n---\n");
    std::fs::create_dir_all(tree.root.join(".claude/agents")).unwrap();
    std::os::unix::fs::symlink(
        "../../.agents/agents/work.md",
        tree.root.join(".claude/agents/work.md"),
    )
    .unwrap();
    tree.write(".claude/agents/reviewer.md", "---\nmodel: haiku\n---\n");

    let (code, _, err) = status(&tree.root, &["--lint"]);
    assert_eq!(code, 1, "{err}");
    assert_eq!(
        err,
        concat!(
            ".agents/agents/orchestrator.md: model \"opus\" differs from [agents.models] orchestrator = \"sonnet\"\n",
            ".agents/agents/work.md: model \"inherit\" (inherits \"sonnet\" from [agents.models] orchestrator) differs from [agents.models] executor = \"opus\"\n",
            ".claude/agents/reviewer.md: model \"haiku\" differs from [agents.models] reviewer = \"sonnet\"\n",
        )
    );
}

#[test]
fn agent_model_lint_keeps_distinct_roles_for_the_same_linked_file() {
    let tree = model_tree();
    tree.write(".agents/agents/executor.md", "---\nmodel: haiku\n---\n");
    std::fs::create_dir_all(tree.root.join(".claude/agents")).unwrap();
    for role in ["executor", "reviewer"] {
        std::os::unix::fs::symlink(
            "../../.agents/agents/executor.md",
            tree.root.join(format!(".claude/agents/{role}.md")),
        )
        .unwrap();
    }

    let (code, _, err) = status(&tree.root, &["--lint"]);
    assert_eq!(code, 1, "{err}");
    assert_eq!(
        err,
        concat!(
            ".agents/agents/executor.md: model \"haiku\" differs from [agents.models] executor = \"opus\"\n",
            ".claude/agents/reviewer.md: model \"haiku\" differs from [agents.models] reviewer = \"sonnet\"\n",
        )
    );
}

#[test]
fn agent_model_lint_passes_on_matching_or_unconfigured_definitions() {
    let tree = model_tree();
    tree.write(
        ".agents/agents/executor.md",
        "---\nmodel: opus  # explicit\n---\n",
    );
    tree.write(".agents/agents/reviewer.md", "---\nmodel: inherit\n---\n");
    tree.write(".agents/agents/assessor.md", "---\nmodel: haiku\n---\n");
    tree.write(".agents/agents/other.md", "---\nmodel: haiku\n---\n");
    tree.write(
        ".claude/agents/executor.md",
        "---\nmetadata:\n  model: haiku\n---\nmodel: haiku\n",
    );
    let (code, _, err) = status(&tree.root, &["--lint"]);
    assert_eq!(code, 0, "{err}");
    assert!(err.is_empty(), "{err}");
}

#[test]
fn agent_model_lint_passes_when_there_are_no_definitions() {
    let tree = model_tree();
    let (code, _, err) = status(&tree.root, &["--lint"]);
    assert_eq!(code, 0, "{err}");
    assert!(err.is_empty(), "{err}");
}

#[test]
fn agent_model_lint_does_not_guess_an_unconfigured_orchestrators_model() {
    let tree = model_tree();
    tree.write("symphony.toml", "[agents.models]\nexecutor = 'opus'\n");
    tree.write(".agents/agents/executor.md", "---\nmodel: inherit\n---\n");
    let (code, _, err) = status(&tree.root, &["--lint"]);
    assert_eq!(code, 0, "{err}");
    assert!(err.is_empty(), "{err}");
}
