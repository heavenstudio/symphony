//! The loop's own tasks, filed by the land that reaches their count (docs/workflow/TASKS.md,
//! "Dreams and refactor reviews"): a *dream*, which reads the tasks closed since the last one and
//! files what that record shows should change, and a *refactor review*, which reads the code they
//! landed and refactors it, and a *release candidate*, which verifies a stable branch ([`RECURRING_LOOKS`]).
//!
//! - **Off unless set.** `[dreams] every`, `refactor_every` and `release_every` in the main
//!   checkout's project file are each kind's count; none written, or 0, files none. They are read as
//!   `[experiments]` is, from the file alone: neither the board's store nor the local file holds
//!   them, the loop's own trigger being one value for the machine.
//! - **Counted, never kept.** A kind's window opens where the newest top-level task of its kind
//!   was filed; with none on the board, where the newest report in its folder landed, by the
//!   default branch's first-parent line; with neither, at the board's start ([`Opens`]). Its count
//!   is the top-level tasks done since, each by when it took that status (the replay `tasks list
//!   --json` gives as `in_status_since`), but the regenerator's, the owner's saves (the release
//!   cadence's one reading, [`crate::counted`]) and the loop's own ([`counts`]). A cancelled task
//!   and a subtask never count; a close as covered by another's landing, or as concluded, does, as
//!   a done task an agent worked, but files nothing itself: it is no land, and the next land reads
//!   the whole window ([`Window`]). A window a report opens can count the task that landed the
//!   report, where the board closed it after the commit's time: one task, until the first of its
//!   kind is filed.
//! - **Asked at each land.** Once a land has closed its task it asks, under the land's lock, for
//!   each kind its count sets ([`file_due`]): while one of its kind is open none is filed, and the
//!   count goes on from that one's filing; at the count, one is filed ready from its template
//!   ([`Template`]) and given to an orchestrator as any task is. Two lands of one repository hold
//!   the lock in turn, so the second reads what the first filed, and the slug, unique on the
//!   board, refuses a second filing all the same. A day that has one already gets `-2`, `-3`
//!   after its date ([`slug`]).
//! - **Its template** is the project's copy of the one `symphony init` installs beside the
//!   orchestrator's skill ([`TEMPLATES`]), with the project's own words after it from the file
//!   beside it ([`Look::own`]), which init never writes. Its blanks are filled ([`Blanks`]); its
//!   front matter gives the task's title and links.

use crate::counted::Kind;
use crate::health::FINISHED;
use crate::stages::{self, Facts};
use crate::{NewSession, NewTask, Store, Task};
use std::path::Path;

/// Where a project holds the templates: beside the orchestrator's skill, which `symphony init`
/// installs with them.
pub const TEMPLATES: &str = ".agents/skills/task-orchestrator";
/// What names the file of a project's own words for a template, after the template's stem.
pub const OWN: &str = ".project.md";
/// The table of the project file the counts are written in.
pub const TABLE: &str = "dreams";

/// One kind of the loop's own tasks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    /// What it is called in a line.
    pub name: &'static str,
    /// What its tasks' slugs start with, the day's date after it.
    pub prefix: &'static str,
    /// Its count's key in `[dreams]`.
    pub key: &'static str,
    /// Its template's file in [`TEMPLATES`].
    pub template: &'static str,
    /// The folder of the project its reports are written in, which opens its window where the
    /// board holds none of its tasks.
    pub reports: &'static str,
}

/// A dream: what the tasks closed since the last one show should change.
pub const DREAM: Look = Look {
    name: "dream",
    prefix: "dream/",
    key: "every",
    template: "dream.md",
    reports: "docs/history/dreams",
};

/// A refactor review: the code the tasks closed since the last one landed, refactored.
pub const REFACTOR_REVIEW: Look = Look {
    name: "refactor review",
    prefix: "refactor-review/",
    key: "refactor_every",
    template: "refactor-review.md",
    reports: "docs/history/refactor-reviews",
};

/// A release candidate: whole-project verification and stabilization on its own branch.
pub const RELEASE_CANDIDATE: Look = Look {
    name: "release candidate",
    prefix: "release-candidate/",
    key: "release_every",
    template: "release-candidate.md",
    reports: "docs/history/release-candidates",
};

/// The dream and refactor review kinds.
pub const LOOKS: [Look; 2] = [DREAM, REFACTOR_REVIEW];

/// Every recurring kind, in the order a land asks for them.
pub const RECURRING_LOOKS: [Look; 3] = [DREAM, REFACTOR_REVIEW, RELEASE_CANDIDATE];

impl Look {
    /// Whether `slug` is one of its tasks, or under one.
    pub fn holds(&self, slug: &str) -> bool {
        slug.starts_with(self.prefix)
    }

    /// The file of the project's own words for its template, beside it: `dream.project.md`.
    pub fn own(&self) -> String {
        let stem = self.template.strip_suffix(".md").unwrap_or(self.template);
        format!("{stem}{OWN}")
    }
}

/// Whether `slug` is one of the loop's own tasks, or under one.
pub fn the_loops_own(slug: &str) -> bool {
    RECURRING_LOOKS.iter().any(|look| look.holds(slug))
}

/// Whether the close of a top-level task `slug` counts toward a recurring task: an
/// agent's work ([`Kind::Worked`]), and none of the loop's own, which would count themselves. The
/// same reading says which filing an experiment puts in an arm ([`crate::experiment::takes`]).
pub fn counts(slug: &str) -> bool {
    Kind::of(slug) == Kind::Worked && !the_loops_own(slug)
}

/// The dream and refactor review counts in `[dreams]`, 0 where none is written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// A dream once this many counted tasks closed since the last.
    pub every: u32,
    /// A refactor review likewise.
    pub refactor_every: u32,
}

impl Settings {
    /// The keys for the dream and refactor review counts, in document order.
    pub const KEYS: [&str; 2] = [DREAM.key, REFACTOR_REVIEW.key];

    /// `[dreams]` of the project file `text`, every key it leaves out 0; refused, naming the key,
    /// where a value is not a whole number of tasks.
    pub fn parse(text: &str) -> Result<Settings, String> {
        Self::parse_counts(text).map(|(settings, _)| settings)
    }

    // Keep the public Settings struct constructible with its original fields.
    fn parse_counts(text: &str) -> Result<(Settings, u32), String> {
        let file: toml::Table =
            toml::from_str(text).map_err(|e| format!("symphony.toml: {}", e.message()))?;
        let mut settings = Settings::default();
        let mut release_every = 0;
        let Some(table) = file.get(TABLE) else {
            return Ok((settings, release_every));
        };
        let table =
            (table.as_table()).ok_or_else(|| format!("symphony.toml: [{TABLE}] is a table"))?;
        for (key, value) in table {
            let named = format!("symphony.toml: [{TABLE}] {key}");
            let count = || {
                (value.as_integer())
                    .and_then(|n| u32::try_from(n).ok())
                    .ok_or_else(|| format!("{named} is a whole number of tasks, 0 for none"))
            };
            match key.as_str() {
                "every" => settings.every = count()?,
                "refactor_every" => settings.refactor_every = count()?,
                "release_every" => release_every = count()?,
                other => {
                    return Err(format!(
                        "symphony.toml: [{TABLE}] {other} is no key of the table, which takes {}",
                        RECURRING_LOOKS.map(|look| look.key).join(", ")
                    ));
                }
            }
        }
        Ok((settings, release_every))
    }

    /// The settings the project file at `path` writes: none where there is no file.
    pub fn of(path: &Path) -> Result<Settings, String> {
        Self::counts_of(path).map(|(settings, _)| settings)
    }

    fn counts_of(path: &Path) -> Result<(Settings, u32), String> {
        match std::fs::read_to_string(path) {
            Ok(text) => Self::parse_counts(&text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok((Settings::default(), 0)),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }

    /// The dream or refactor review count of `look`: 0 for any other look.
    pub fn every(&self, look: &Look) -> u32 {
        match *look {
            DREAM => self.every,
            REFACTOR_REVIEW => self.refactor_every,
            _ => 0,
        }
    }
}

/// Where a kind's window opens.
#[derive(Clone, Debug, PartialEq)]
pub enum Opens {
    /// Where the newest top-level task of its kind on the board was filed.
    Filed { slug: String, at: f64 },
    /// Where the newest report in its folder landed, the board holding none of its tasks.
    Report { path: String, at: f64 },
    /// At the board's start: neither.
    Start,
}

impl Opens {
    /// Where a kind's window opens: at the newest of its top-level tasks `filed`, else at the
    /// report `report` reads, which is read only where none is filed, else at the board's start.
    pub fn of(filed: &[Filed], report: impl FnOnce() -> Option<(String, f64)>) -> Opens {
        let newest = (filed.iter()).max_by(|a, b| a.created.total_cmp(&b.created));
        match newest {
            Some(newest) => Opens::Filed {
                slug: newest.slug.clone(),
                at: newest.created,
            },
            None => report().map_or(Opens::Start, |(path, at)| Opens::Report { path, at }),
        }
    }

    /// When it opens: a close counts after it.
    pub fn at(&self) -> f64 {
        match self {
            Opens::Filed { at, .. } | Opens::Report { at, .. } => *at,
            Opens::Start => 0.0,
        }
    }

    /// The last one, as a brief names it: its slug, its report, or none.
    pub fn said(&self) -> String {
        match self {
            Opens::Filed { slug, .. } => slug.clone(),
            Opens::Report { path, .. } => path.clone(),
            Opens::Start => "none: this is the first".into(),
        }
    }
}

/// A top-level task of one kind as the board holds it.
#[derive(Clone, Debug, PartialEq)]
pub struct Filed {
    pub slug: String,
    pub created: f64,
    pub status: String,
}

impl Filed {
    fn of(task: &Task) -> Filed {
        Filed {
            slug: task.slug.clone(),
            created: task.created,
            status: task.status.clone(),
        }
    }
}

/// A top-level task done, and when it took that status.
#[derive(Clone, Debug, PartialEq)]
pub struct Close {
    pub slug: String,
    pub at: f64,
}

/// One kind's window.
#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    pub look: Look,
    pub opens: Opens,
    /// A task of its kind still open, which holds the next back.
    pub open: Option<String>,
    /// The counted closes after it opened, in the order they closed.
    pub counted: Vec<Close>,
}

impl Window {
    /// `look`'s window from `opens` over the board's top-level `closes`, its own top-level tasks
    /// `filed` saying whether one is open.
    pub fn of(look: Look, filed: &[Filed], opens: Opens, closes: &[Close]) -> Window {
        let open = (filed.iter())
            .find(|task| !FINISHED.contains(&task.status.as_str()))
            .map(|task| task.slug.clone());
        let since = opens.at();
        let mut counted: Vec<Close> = (closes.iter())
            .filter(|close| close.at > since && counts(&close.slug))
            .cloned()
            .collect();
        crate::order::sort_by(&mut counted, &|a: &Close, b: &Close| {
            a.at.total_cmp(&b.at).then_with(|| a.slug.cmp(&b.slug))
        });
        Window {
            look,
            opens,
            open,
            counted,
        }
    }

    /// Whether one is due at the count `every`: none open, and that many counted. Never at 0.
    pub fn due(&self, every: u32) -> bool {
        every > 0
            && self.open.is_none()
            && self.counted.len() >= usize::try_from(every).unwrap_or(usize::MAX)
    }

    /// The blanks of the brief filed under `slug`.
    pub fn blanks(&self, slug: &str) -> Blanks {
        let named = |close: Option<&Close>| close.map_or_else(String::new, |c| c.slug.clone());
        Blanks {
            date: slug.strip_prefix(self.look.prefix).unwrap_or(slug).into(),
            prev: self.opens.said(),
            n: self.counted.len(),
            first: named(self.counted.first()),
            last: named(self.counted.last()),
        }
    }
}

/// The blanks a template may hold, each filled from [`Blanks`].
pub const BLANKS: [&str; 5] = ["{DATE}", "{PREV}", "{N}", "{FIRST}", "{LAST}"];

/// What a brief's blanks are filled with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blanks {
    /// `{DATE}`: the new task's name after its kind's prefix, its date with any `-N` after it.
    pub date: String,
    /// `{PREV}`: the last one ([`Opens::said`]).
    pub prev: String,
    /// `{N}`: the tasks counted.
    pub n: usize,
    /// `{FIRST}` and `{LAST}`: the first and last of them to close.
    pub first: String,
    pub last: String,
}

impl Blanks {
    /// `text` with each of [`BLANKS`] filled; any other brace left as it is.
    pub fn fill(&self, text: &str) -> String {
        let n = self.n.to_string();
        let values = [&self.date, &self.prev, &n, &self.first, &self.last];
        (BLANKS.iter().zip(values)).fold(text.to_string(), |text, (blank, value)| {
            text.replace(blank, value)
        })
    }
}

/// A template as a project holds it: the title and the links its front matter gives, and the
/// brief after it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Template {
    pub title: String,
    pub links: Vec<String>,
    pub body: String,
}

impl Template {
    /// `text`: its front matter, between two `---` lines at its top, `title: TEXT` once and
    /// `link: DOC#HEADING` as often as it links, then its brief. Refused for another key.
    pub fn parse(text: &str) -> Result<Template, String> {
        let mut template = Template::default();
        let body = match text.strip_prefix("---\n") {
            Some(rest) => {
                let (front, body) = (rest.split_once("\n---\n"))
                    .or_else(|| rest.strip_suffix("\n---").map(|front| (front, "")))
                    .ok_or("its front matter has no closing `---` line")?;
                for line in front.lines().filter(|line| !line.trim().is_empty()) {
                    let (key, value) = (line.split_once(':')).ok_or_else(|| {
                        format!("its front matter's line {line:?} is no `key: value`")
                    })?;
                    let value = value.trim().to_string();
                    match key.trim() {
                        "title" => template.title = value,
                        "link" => template.links.push(value),
                        other => {
                            return Err(format!(
                                "its front matter names {other:?}, which is neither title nor link"
                            ));
                        }
                    }
                }
                body
            }
            None => text,
        };
        template.body = body.trim().to_string();
        Ok(template)
    }

    /// `look`'s template in the checkout at `root`, the project's own words beside it after it:
    /// their links added, their title in its place where they give one. Refused where the template
    /// cannot be read, has no title, or either file's front matter is not one.
    pub fn read(root: &Path, look: &Look) -> Result<Template, String> {
        let folder = root.join(TEMPLATES);
        let path = folder.join(look.template);
        let text = std::fs::read_to_string(&path).map_err(|e| {
            format!(
                "its template {TEMPLATES}/{} cannot be read ({e})",
                look.template
            )
        })?;
        let mut template = Template::parse(&text)
            .map_err(|why| format!("its template {TEMPLATES}/{}: {why}", look.template))?;
        let own = look.own();
        match std::fs::read_to_string(folder.join(&own)) {
            Ok(text) => {
                let words = Template::parse(&text)
                    .map_err(|why| format!("the project's words {TEMPLATES}/{own}: {why}"))?;
                if !words.title.is_empty() {
                    template.title = words.title;
                }
                template.links.extend(words.links);
                if !words.body.is_empty() {
                    template.body = format!("{}\n\n{}", template.body, words.body);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("the project's words {TEMPLATES}/{own} ({e})")),
        }
        if template.title.is_empty() {
            return Err(format!(
                "its template {TEMPLATES}/{} gives no title",
                look.template
            ));
        }
        Ok(template)
    }

    /// It with each blank filled.
    pub fn filled(&self, blanks: &Blanks) -> Template {
        Template {
            title: blanks.fill(&self.title),
            links: self.links.iter().map(|link| blanks.fill(link)).collect(),
            body: blanks.fill(&self.body),
        }
    }
}

/// The slug of `look`'s task filed on `date` (`YYYY-MM-DD`): its prefix and the date, with `-2`,
/// `-3`… after it where the board has that slug already (`taken`).
pub fn slug(look: &Look, date: &str, taken: &[String]) -> String {
    let first = format!("{}{date}", look.prefix);
    let free = |slug: &String| !taken.contains(slug);
    std::iter::once(first.clone())
        .chain((2..).map(|n| format!("{first}-{n}")))
        .find(free)
        .unwrap_or(first)
}

/// When the newest report in `folder` of the main checkout `main` landed on `branch`, and its
/// path: the newest commit of the branch's first-parent line that added a file there. None where
/// none did, or git cannot say.
pub fn report(main: &Path, branch: &str, folder: &str) -> Option<(String, f64)> {
    let said = crate::sweep::git::git(
        main,
        &[
            "log",
            "-1",
            "--first-parent",
            "--diff-merges=first-parent",
            "--diff-filter=A",
            "--format=%ct",
            "--name-only",
            branch,
            "--",
            folder,
        ],
    )?;
    if !said.status.success() {
        return None;
    }
    let said = String::from_utf8_lossy(&said.stdout);
    let mut lines = said.lines().filter(|line| !line.trim().is_empty());
    let at: f64 = lines.next()?.trim().parse().ok()?;
    let mut added: Vec<&str> = lines.collect();
    crate::order::sort_by(&mut added, &Ord::cmp);
    Some((added.last()?.to_string(), at))
}

/// What a land asks once it has closed its task, in the main checkout `main` whose default branch
/// is `branch`: for each kind its count in the project file sets, the one its window makes due,
/// filed. A line for each filed, or for one due that could not be; none where nothing was due, and
/// nothing read of the board where no count is set.
pub fn file_due(store: &Store, main: &Path, branch: &str) -> Vec<String> {
    let (settings, release_every) = match Settings::counts_of(&main.join(crate::project::FILE)) {
        Ok(counts) => counts,
        Err(why) => {
            return vec![format!(
                "⚠ [{TABLE}] was not read, so nothing was filed: {why}"
            )];
        }
    };
    let looks: Vec<(Look, u32)> = (RECURRING_LOOKS.iter())
        .map(|look| {
            let every = if *look == RELEASE_CANDIDATE {
                release_every
            } else {
                settings.every(look)
            };
            (*look, every)
        })
        .filter(|(_, every)| *every > 0)
        .collect();
    if looks.is_empty() {
        return Vec::new();
    }
    let (windows, taken) = match windows(store, main, branch, &looks) {
        Ok(read) => read,
        Err(why) => {
            return vec![format!(
                "⚠ the board was not read for recurring tasks, so nothing was \
                 filed: {why}"
            )];
        }
    };
    (windows.iter().zip(&looks))
        .filter(|(window, (_, every))| window.due(*every))
        .map(|(window, (_, every))| file(store, main, window, *every, &taken))
        .collect()
}

/// The windows of `looks` on the board, and every slug it holds.
fn windows(
    store: &Store,
    main: &Path,
    branch: &str,
    looks: &[(Look, u32)],
) -> Result<(Vec<Window>, Vec<String>), crate::Error> {
    let taken = store.task_slugs(None)?;
    let ours: Vec<String> = (taken.iter())
        .filter(|slug| the_loops_own(slug))
        .cloned()
        .collect();
    let ours = store.tasks_by_slug(&ours)?;
    let opened: Vec<(Look, Vec<Filed>, Opens)> = (looks.iter())
        .map(|(look, _)| {
            let filed: Vec<Filed> = (ours.iter())
                .filter(|task| task.parent.is_none() && look.holds(&task.slug))
                .map(Filed::of)
                .collect();
            let opens = Opens::of(&filed, || report(main, branch, look.reports));
            (*look, filed, opens)
        })
        .collect();
    let since = (opened.iter())
        .map(|(_, _, opens)| opens.at())
        .fold(f64::INFINITY, f64::min);
    let closes: Vec<Close> = (store.stage_records(since)?.iter())
        .filter(|record| record.status == "done")
        .map(|record| Close {
            slug: record.slug.clone(),
            at: stages::in_status_since(
                Facts {
                    status: &record.status,
                    created: record.created,
                    updated: record.updated,
                },
                &record.lines,
            ),
        })
        .collect();
    let windows = (opened.into_iter())
        .map(|(look, filed, opens)| Window::of(look, &filed, opens, &closes))
        .collect();
    Ok((windows, taken))
}

/// `window`'s task filed from its template in `main`, ready, by a filer session of the board's own,
/// and given to an orchestrator: the line saying so, or why it was not.
fn file(store: &Store, main: &Path, window: &Window, every: u32, taken: &[String]) -> String {
    let look = window.look;
    let due = format!(
        "a {} is due, {} counted tasks closed since {} ([{TABLE}] {} = {every})",
        look.name,
        window.counted.len(),
        window.opens.said(),
        look.key
    );
    let template = match Template::read(main, &look) {
        Ok(template) => template,
        Err(why) => {
            return format!("⚠ {due}, but {why}: `symphony init` installs it; nothing was filed");
        }
    };
    let day = crate::sys::local_minute(store.now());
    let slug = slug(&look, day.get(..10).unwrap_or(&day), taken);
    let filled = template.filled(&window.blanks(&slug));
    let filer = match store.register(&NewSession::new(crate::red::FILER)) {
        Ok(session) => session.row.handle,
        Err(error) => return format!("⚠ {due}, but no filer could register: {error}"),
    };
    let made = store.create(&NewTask {
        slug: slug.clone(),
        title: filled.title,
        by: filer.clone(),
        body: filled.body,
        links: filled.links,
        ..NewTask::default()
    });
    let given = made
        .as_ref()
        .ok()
        .map(|_| store.give_filed(&slug, &filer, None));
    let _ = store.leave(&filer);
    match (made, given) {
        (Err(error), _) => format!("⚠ {due}, but {slug} was not filed: {error}"),
        (Ok(_), Some(Ok(Some(orchestrator)))) => {
            format!("filed {slug}: {due}; given to {orchestrator}")
        }
        (Ok(_), _) => format!("filed {slug}: {due}; no orchestrator holds it yet"),
    }
}

#[cfg(test)]
#[path = "dreams_tests.rs"]
mod tests;
