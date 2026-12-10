use super::*;
use std::fs;
use std::path::PathBuf;

/// A folder of its own under the system's temporary one, removed when dropped.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("dreams-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn git(&self, args: &[&str]) -> String {
        let done = crate::sys::output(crate::sys::git().current_dir(&self.0).args(args)).unwrap();
        assert!(done.status.success(), "git {args:?}: {done:?}");
        String::from_utf8_lossy(&done.stdout).trim().to_string()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn filed(slug: &str, created: f64, status: &str) -> Filed {
    Filed {
        slug: slug.into(),
        created,
        status: status.into(),
    }
}

fn close(slug: &str, at: f64) -> Close {
    Close {
        slug: slug.into(),
        at,
    }
}

fn slugs(window: &Window) -> Vec<&str> {
    window.counted.iter().map(|c| c.slug.as_str()).collect()
}

#[test]
fn no_table_or_no_key_is_none_filed_and_each_count_is_read_by_its_key() {
    assert_eq!(Settings::parse("").unwrap(), Settings::default());
    assert_eq!(
        Settings::parse("[limits]\nlow_volume = 2\n").unwrap(),
        Settings::default()
    );
    let both = Settings::parse("[dreams]\nevery = 50\nrefactor_every = 25\n").unwrap();
    assert_eq!((both.every(&DREAM), both.every(&REFACTOR_REVIEW)), (50, 25));
    let one = Settings::parse("[dreams]\nrefactor_every = 0\nevery = 3\n").unwrap();
    assert_eq!((one.every(&DREAM), one.every(&REFACTOR_REVIEW)), (3, 0));
}

#[test]
fn a_look_none_of_the_kinds_has_no_count_whatever_its_key() {
    let both = Settings {
        every: 50,
        refactor_every: 25,
    };
    let other = Look {
        name: "nightmare",
        prefix: "nightmare/",
        ..DREAM
    };
    assert_eq!(other.key, DREAM.key);
    assert_eq!(both.every(&other), 0, "a key alone does not name a count");
}

#[test]
fn a_count_that_is_no_whole_number_or_a_key_the_table_lacks_is_refused_by_name() {
    for (text, said) in [
        (
            "[dreams]\nevery = -1\n",
            "symphony.toml: [dreams] every is a whole number of tasks, 0 for none",
        ),
        (
            "[dreams]\nrefactor_every = 2.5\n",
            "symphony.toml: [dreams] refactor_every is a whole number of tasks, 0 for none",
        ),
        (
            "[dreams]\nevery = \"50\"\n",
            "symphony.toml: [dreams] every is a whole number of tasks, 0 for none",
        ),
        (
            "[dreams]\nrefactor = 25\n",
            "symphony.toml: [dreams] refactor is no key of the table, which takes every, \
             refactor_every, release_every",
        ),
        ("dreams = 50\n", "symphony.toml: [dreams] is a table"),
    ] {
        assert_eq!(Settings::parse(text).unwrap_err(), said, "{text}");
    }
    assert!(
        Settings::parse("[dreams\n")
            .unwrap_err()
            .starts_with("symphony.toml: ")
    );
}

#[test]
fn a_project_with_no_file_has_no_counts_and_one_unreadable_is_said() {
    let folder = Folder::new("settings");
    assert_eq!(
        Settings::of(&folder.0.join("symphony.toml")).unwrap(),
        Settings::default()
    );
    folder.write("symphony.toml", "[dreams]\nevery = 4\n");
    assert_eq!(
        Settings::of(&folder.0.join("symphony.toml")).unwrap().every,
        4
    );
    // A folder where the file should be: it cannot be read, and says where.
    fs::create_dir_all(folder.0.join("folder.toml")).unwrap();
    let why = Settings::of(&folder.0.join("folder.toml")).unwrap_err();
    assert!(why.contains("folder.toml"), "{why}");
}

#[test]
fn only_an_agents_work_counts_never_the_regenerators_a_save_or_the_loops_own() {
    for slug in [
        "app/x",
        "tests/release-red-verify-3",
        "docs/owner-saves-explained",
    ] {
        assert!(counts(slug), "{slug}");
    }
    for slug in [
        "generated/outputs-at-3b1875dd162f-c1572f6",
        "docs/owner-save-660",
        "dream/2026-12-01",
        "refactor-review/2026-12-02-2",
    ] {
        assert!(!counts(slug), "{slug}");
    }
    assert!(the_loops_own("dream/2026-12-01/a-slice"));
    assert!(!the_loops_own("refactor/2026-12-02"));
    assert_eq!(
        (DREAM.own(), REFACTOR_REVIEW.own()),
        (
            "dream.project.md".into(),
            "refactor-review.project.md".into()
        )
    );
}

#[test]
fn a_window_opens_at_the_newest_filing_and_reads_a_report_only_where_none_is_filed() {
    let tasks = [
        filed("dream/2026-12-01", 100.0, "done"),
        filed("dream/2026-12-02", 300.0, "done"),
        filed("dream/2026-11-30", 50.0, "cancelled"),
    ];
    let opens = Opens::of(&tasks, || panic!("no report is read while one is filed"));
    assert_eq!(
        opens,
        Opens::Filed {
            slug: "dream/2026-12-02".into(),
            at: 300.0
        }
    );
    assert_eq!(opens.said(), "dream/2026-12-02");
    let report = Opens::of(&[], || {
        Some(("docs/history/refactor-reviews/2026-12-02.md".into(), 200.0))
    });
    assert_eq!(report.at(), 200.0);
    assert_eq!(report.said(), "docs/history/refactor-reviews/2026-12-02.md");
    let start = Opens::of(&[], || None);
    assert_eq!((start.clone(), start.at()), (Opens::Start, 0.0));
    assert_eq!(start.said(), "none: this is the first");
}

#[test]
fn a_window_counts_an_agents_closes_after_it_opened_in_the_order_they_closed() {
    let opens = Opens::Filed {
        slug: "dream/2026-12-01".into(),
        at: 100.0,
    };
    let closes = [
        close("app/before", 99.0),
        close("app/at-the-filing", 100.0),
        close("tests/third", 130.0),
        close("app/first", 110.0),
        close("generated/outputs-at-aaa-bbb", 112.0),
        close("docs/owner-save-7", 113.0),
        close("dream/2026-12-01", 114.0),
        close("refactor-review/2026-12-01", 115.0),
        close("release-candidate/2026-12-01", 116.0),
        close("app/second", 120.0),
        close("app/second-too", 120.0),
    ];
    let window = Window::of(DREAM, &[], opens, &closes);
    assert_eq!(
        slugs(&window),
        ["app/first", "app/second", "app/second-too", "tests/third"]
    );
    assert!(window.due(4) && window.due(3) && !window.due(5));
    assert!(!window.due(0), "0 files none, whatever was counted");
}

#[test]
fn while_one_of_its_kind_is_open_none_is_due_however_many_closed() {
    let tasks = [
        filed("dream/2026-12-01", 100.0, "done"),
        filed("dream/2026-12-02", 200.0, "in_progress"),
    ];
    let closes: Vec<Close> = (0..9)
        .map(|n| close(&format!("app/t{n}"), 201.0 + f64::from(n)))
        .collect();
    let window = Window::of(DREAM, &tasks, Opens::of(&tasks, || None), &closes);
    assert_eq!(window.open.as_deref(), Some("dream/2026-12-02"));
    assert_eq!(window.counted.len(), 9, "the count goes on from its filing");
    assert!(!window.due(3));
    // Closed, the count it reached files the next at once.
    let tasks = [tasks[0].clone(), filed("dream/2026-12-02", 200.0, "done")];
    let window = Window::of(DREAM, &tasks, Opens::of(&tasks, || None), &closes);
    assert!(window.open.is_none() && window.due(3));
}

#[test]
fn the_blanks_name_the_new_one_the_last_one_the_count_and_its_first_and_last() {
    let opens = Opens::Filed {
        slug: "dream/2026-12-01".into(),
        at: 0.0,
    };
    let closes = [
        close("app/b", 2.0),
        close("app/a", 1.0),
        close("app/c", 3.0),
    ];
    let window = Window::of(DREAM, &[], opens, &closes);
    let blanks = window.blanks("dream/2026-12-02-2");
    assert_eq!(
        blanks,
        Blanks {
            date: "2026-12-02-2".into(),
            prev: "dream/2026-12-01".into(),
            n: 3,
            first: "app/a".into(),
            last: "app/c".into(),
        }
    );
    assert_eq!(
        blanks.fill("{N} closed since {PREV}, {FIRST} to {LAST}: dream/{DATE}, {OTHER} {N}"),
        "3 closed since dream/2026-12-01, app/a to app/c: dream/2026-12-02-2, {OTHER} 3"
    );
    let none = Window::of(DREAM, &[], Opens::Start, &[]).blanks("dream/2026-12-02");
    assert_eq!(
        (none.first.as_str(), none.last.as_str(), none.n),
        ("", "", 0)
    );
}

#[test]
fn a_days_slug_takes_the_next_number_free_on_the_board() {
    let taken =
        |slugs: &[&str]| -> Vec<String> { slugs.iter().map(|s| (*s).to_string()).collect() };
    assert_eq!(slug(&DREAM, "2026-12-02", &[]), "dream/2026-12-02");
    let day = taken(&["dream/2026-12-01", "dream/2026-12-02"]);
    assert_eq!(slug(&DREAM, "2026-12-02", &day), "dream/2026-12-02-2");
    let more = taken(&[
        "dream/2026-12-02",
        "dream/2026-12-02-2",
        "dream/2026-12-02/slice",
    ]);
    assert_eq!(slug(&DREAM, "2026-12-02", &more), "dream/2026-12-02-3");
    assert_eq!(
        slug(&REFACTOR_REVIEW, "2026-12-02", &more),
        "refactor-review/2026-12-02"
    );
}

#[test]
fn a_templates_front_matter_gives_its_title_and_links_and_the_rest_is_its_brief() {
    let template = Template::parse(
        "---\ntitle: A dream: the last {N}\nlink: docs/a.md#One\n\nlink: docs/b.md#Two\n---\n\n\
         **What.** It.\n\n",
    )
    .unwrap();
    assert_eq!(
        template,
        Template {
            title: "A dream: the last {N}".into(),
            links: vec!["docs/a.md#One".into(), "docs/b.md#Two".into()],
            body: "**What.** It.".into(),
        }
    );
    // With none, the whole text is the brief; front matter alone leaves none.
    assert_eq!(Template::parse("Words.\n").unwrap().body, "Words.");
    assert_eq!(
        Template::parse("---\nlink: docs/a.md#A\n---")
            .unwrap()
            .links,
        ["docs/a.md#A"]
    );
    for (text, said) in [
        (
            "---\ntitle: T\n",
            "its front matter has no closing `---` line",
        ),
        (
            "---\nname: T\n---\n",
            "its front matter names \"name\", which is neither title nor link",
        ),
        (
            "---\njust words\n---\n",
            "its front matter's line \"just words\" is no `key: value`",
        ),
    ] {
        assert_eq!(Template::parse(text).unwrap_err(), said, "{text}");
    }
}

#[test]
fn a_template_is_read_with_the_projects_own_words_after_it_and_filled() {
    let root = Folder::new("templates");
    let missing = Template::read(&root.0, &DREAM).unwrap_err();
    assert!(
        missing
            .starts_with("its template .agents/skills/task-orchestrator/dream.md cannot be read ("),
        "{missing}"
    );
    root.write(
        ".agents/skills/task-orchestrator/dream.md",
        "---\ntitle: A dream: the last {N}\n---\n\nRead since {PREV}.\n",
    );
    let alone = Template::read(&root.0, &DREAM).unwrap();
    assert_eq!(
        (alone.title.as_str(), alone.links.len(), alone.body.as_str()),
        ("A dream: the last {N}", 0, "Read since {PREV}.")
    );
    root.write(
        ".agents/skills/task-orchestrator/dream.project.md",
        "---\nlink: docs/dreaming.md#The dream\n---\n\n**This project.** Report {DATE}.\n",
    );
    let blanks = Blanks {
        date: "2026-12-02".into(),
        prev: "dream/2026-12-01".into(),
        n: 3,
        first: "app/a".into(),
        last: "app/c".into(),
    };
    let filled = Template::read(&root.0, &DREAM).unwrap().filled(&blanks);
    assert_eq!(
        filled,
        Template {
            title: "A dream: the last 3".into(),
            links: vec!["docs/dreaming.md#The dream".into()],
            body: "Read since dream/2026-12-01.\n\n**This project.** Report 2026-12-02.".into(),
        }
    );
    // The project's own title stands in the template's.
    root.write(
        ".agents/skills/task-orchestrator/dream.project.md",
        "---\ntitle: Ours: {N}\n---\n",
    );
    let ours = Template::read(&root.0, &DREAM).unwrap();
    assert_eq!(
        (ours.title.as_str(), ours.body.as_str()),
        ("Ours: {N}", "Read since {PREV}.")
    );
    // A template that gives no title files nothing, and a broken front matter says whose it is.
    root.write(
        ".agents/skills/task-orchestrator/refactor-review.md",
        "Words.\n",
    );
    assert_eq!(
        Template::read(&root.0, &REFACTOR_REVIEW).unwrap_err(),
        "its template .agents/skills/task-orchestrator/refactor-review.md gives no title"
    );
    root.write(
        ".agents/skills/task-orchestrator/refactor-review.project.md",
        "---\nwho: me\n---\n",
    );
    assert_eq!(
        Template::read(&root.0, &REFACTOR_REVIEW).unwrap_err(),
        "the project's words .agents/skills/task-orchestrator/refactor-review.project.md: its \
         front matter names \"who\", which is neither title nor link"
    );
}

#[test]
fn a_report_is_found_where_the_first_parent_line_added_it_newest_first() {
    let repo = Folder::new("report");
    repo.git(&["init", "-q", "-b", "main"]);
    repo.git(&["config", "user.email", "t@example.com"]);
    repo.git(&["config", "user.name", "T"]);
    repo.write("README.md", "a\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-qm", "start"]);
    let folder = REFACTOR_REVIEW.reports;
    assert_eq!(report(&repo.0, "main", folder), None, "no report yet");
    let commit = |file: &str, when: &str| {
        repo.write(file, "words\n");
        repo.git(&["add", "-A"]);
        let done = crate::sys::output(
            crate::sys::git()
                .current_dir(&repo.0)
                .env("GIT_COMMITTER_DATE", when)
                .args(["commit", "-qm", file]),
        )
        .unwrap();
        assert!(done.status.success());
    };
    commit(
        "docs/history/refactor-reviews/2026-12-01.md",
        "1796100000 +0000",
    );
    commit("docs/other.md", "1796150000 +0000");
    assert_eq!(
        report(&repo.0, "main", folder),
        Some((
            "docs/history/refactor-reviews/2026-12-01.md".into(),
            1_796_100_000.0
        ))
    );
    // A report merged in from a branch counts when the merge landed it.
    repo.git(&["checkout", "-qb", "side"]);
    commit(
        "docs/history/refactor-reviews/2026-12-02.md",
        "1796200000 +0000",
    );
    repo.git(&["checkout", "-q", "main"]);
    let merged = crate::sys::output(
        crate::sys::git()
            .current_dir(&repo.0)
            .env("GIT_COMMITTER_DATE", "1796300000 +0000")
            .args([
                "merge",
                "-q",
                "--no-ff",
                "-m",
                "Merge branch 'side'",
                "side",
            ]),
    )
    .unwrap();
    assert!(merged.status.success(), "{merged:?}");
    assert_eq!(
        report(&repo.0, "main", folder),
        Some((
            "docs/history/refactor-reviews/2026-12-02.md".into(),
            1_796_300_000.0
        ))
    );
    assert_eq!(report(&repo.0, "no-such-branch", folder), None);
}
