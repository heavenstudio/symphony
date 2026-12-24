//! What the regenerator makes where the project delivers by pull request: a task of its own, never
//! a commit on the default branch; one generation for one input key; the land that delivers it as
//! `generated` or refuses it stale; and what a run cut short leaves the next one.

use super::*;
use std::time::Duration;
use symphony_board::land::RECIPE;
use symphony_board::land::regenerate::{self, PENDING, Pending, WITHDRAWN};

/// Each time the bundle was made, a line: `made`, then the task it was made for, where it was made
/// for one (`TASKS_TASK`).
fn runs(r: &Repo) -> Vec<String> {
    (fs::read_to_string(r.dir.join("made"))
        .unwrap_or_default()
        .lines())
    .map(str::to_string)
    .collect()
}

/// How many times the bundle was made of a tip: for no task.
fn made(r: &Repo) -> usize {
    runs(r).iter().filter(|line| *line == "made").count()
}

/// The tasks the bundle was made again for at the commit made of a tip, each time it was.
fn again(r: &Repo) -> Vec<String> {
    (runs(r).iter())
        .filter_map(|line| line.strip_prefix("made "))
        .map(str::to_string)
        .collect()
}

/// The project file of a project that delivers by pull request and makes `gen/out.txt` of
/// `src/*.txt`, counting each time it does and the task it does it for; with `key`, by the key
/// those sources hash to. Made for a task, it records a test for it by the board's recorder (the
/// `tasks` [`BUNDLE_TASKS`] names), as a project's generator does (`just client-check`, a test of
/// the committed client).
fn manifest(r: &Repo, key: bool) -> String {
    let keys = if key {
        "keys = { \"the bundle\" = [\"sh\", \"-c\", \"cat src/*.txt | cksum\"] }\n"
    } else {
        ""
    };
    format!(
        "{DELIVERS}generators = [{{ name = \"the bundle\", outputs = \"gen/\", command = [\"sh\", \
         \"-c\", \"echo made $TASKS_TASK >> '{}'; mkdir -p gen && cat src/*.txt > gen/out.txt && \
         if [ -n \\\"$TASKS_TASK\\\" ]; then \\\"$BUNDLE_TASKS\\\" run --phase test --label \
         'just bundle-check' -- true; fi\"] }}]\n{keys}",
        r.dir.join("made").display()
    )
}

/// A repository delivering by pull request whose bundle is behind its one source, and its host.
fn generating(key: bool) -> (Repo, PathBuf) {
    let r = Repo::new();
    write(&r.root, "src/a.txt", "a\n");
    git(&r.root, &["add", "src"]);
    project_file(&r, &manifest(&r, key));
    let bare = remote(&r);
    (r, bare)
}

/// One run of the regenerator, `host` answering what it asks: what it said, and how it ended.
fn round(r: &Repo, host: Option<&Host>) -> (String, Result<String, String>) {
    let mut out = Vec::new();
    let host = host.map(|host| host as &dyn Transport);
    let result = regenerate::run_by(&r.board.store, &regenerating(r, &[]), &mut out, host);
    (String::from_utf8(out).unwrap(), result)
}

/// Names the `tasks` the bundle's generator records its test by: not `TASKS_BIN`, which names what
/// a land or a dispatch starts, a stand-in in some tests.
const BUNDLE_TASKS: &str = "BUNDLE_TASKS";
/// The recorder's waits at a scratch board's scale, far past what a loaded machine takes.
const SCALED: (&str, &str) = ("TASKS_RUN_WAIT_SCALE", "20");

/// What the regenerator runs with here: a land's environment ([`landing`]), with the `tasks` its
/// generator records by, the recorder's waits [`SCALED`], and `vars`.
fn regenerating(r: &Repo, vars: &[(&str, &str)]) -> Env {
    let mut all = vec![(BUNDLE_TASKS, env!("CARGO_BIN_EXE_tasks")), SCALED];
    all.extend_from_slice(vars);
    landing(r, &all)
}

/// The test its generator recorded at the head gone from the work folder and from the board, as if
/// never recorded: the regenerator's task waits on its tests again, and what follows is a test's to
/// read.
fn unrecorded(r: &Repo) {
    fs::remove_dir_all(work(r)).unwrap();
    r.board.store.raw().table("run").delete().unwrap();
}

fn pending(r: &Repo) -> Option<Pending> {
    Pending::read(&lands(r))
}

/// A commit on main here, pushed to the host: `file` as `text`.
fn on_main(r: &Repo, file: &str, text: &str) -> String {
    write(&r.root, file, text);
    git(&r.root, &["add", "-A"]);
    git(&r.root, &["commit", "-qm", &format!("{file} on main")]);
    git(&r.root, &["push", "-q", "origin", "main"]);
    head(&r.root, "main")
}

/// What a round made, assessed at its head as needing no stamp, by a session that filed and
/// orchestrates nothing: the record, and who lands it.
fn assessed(r: &Repo) -> (Pending, String) {
    round(r, None).1.unwrap();
    let pending = pending(r).unwrap();
    let assessor = r.board.session("reviewer");
    assess(r, &pending.slug, &assessor, &[], &pending.head);
    (pending, r.board.session("orchestrator"))
}

fn status(r: &Repo, slug: &str) -> String {
    r.board.store.get(slug).unwrap().status
}

/// Returns once git would date a commit made now past the second it dated `commit` to, waited for
/// on git's own clock (`git var GIT_COMMITTER_IDENT`): git dates to the second, so two commits of
/// one tree, parent and message are two only a second apart.
fn dating_past(r: &Repo, commit: &str) {
    let dated: u64 = (git(&r.root, &["show", "-s", "--format=%ct", commit]).parse()).unwrap();
    // `NAME <EMAIL> SECONDS ZONE`.
    let now = || {
        let ident = git(&r.root, &["var", "GIT_COMMITTER_IDENT"]);
        ident.rsplit(' ').nth(1).unwrap().parse::<u64>().unwrap()
    };
    test_time::until_true(
        format!("git dating a commit past {dated}, the second of {commit}"),
        test_time::backstop(Duration::from_secs(1)),
        || now() > dated,
    )
    .unwrap();
}

#[test]
fn a_round_files_what_it_made_as_a_task_and_commits_nothing_to_the_default_branch() {
    let (r, bare) = generating(true);
    let tip = head(&r.root, "main");
    let (said, result) = round(&r, None);
    let made_as = pending(&r).unwrap();
    assert_eq!(
        made_as.slug,
        format!("generated/outputs-at-{}-{}", &tip[..12], &made_as.head[..7])
    );
    assert_eq!(made_as.tip, tip);
    assert_eq!(
        result.unwrap(),
        format!(
            "Regenerate the bundle for main at {}: made as {}, awaiting delivery by pull request \
             as {slug}, which the host merges once its stamps stand; nothing committed to main",
            &tip[..7],
            &made_as.head[..7],
            slug = made_as.slug
        ),
        "{said}"
    );
    // Nothing moved, here or there, and nothing was pushed.
    assert_eq!(head(&r.root, "main"), tip);
    assert_eq!(head(&bare, "main"), tip);
    assert_eq!(
        git(&bare, &["for-each-ref", "--format=%(refname)"]),
        "refs/heads/main"
    );
    assert_eq!(git(&r.root, &["status", "--porcelain"]), "");
    // Its branch is the one commit made, on the tip, of the outputs alone.
    let branch = format!("refs/heads/{}", made_as.slug);
    assert_eq!(head(&r.root, &branch), made_as.head);
    assert_eq!(head(&r.root, &format!("{}^", made_as.head)), tip);
    assert_eq!(
        git(&r.root, &["diff", "--name-only", &tip, &made_as.head]),
        "gen/out.txt"
    );
    // Made again at the commit made, for its task, before the task was filed: once.
    assert_eq!((made(&r), again(&r)), (1, vec![made_as.slug.clone()]));
    // A task in review, which the regenerator assessed at its head as needing its tests alone.
    let task = r.board.store.get(&made_as.slug).unwrap();
    assert_eq!(task.status, "review");
    assert_eq!(
        task.title,
        format!("Regenerate the bundle for main at {}", &tip[..7])
    );
    let needs = task.needs().unwrap();
    assert_eq!(
        (needs.stamps, needs.tip.as_deref()),
        (vec!["tests".to_string()], Some(made_as.head.as_str()))
    );
    assert!(
        needs
            .why
            .starts_with("tests: the regenerator's commit of gen/ alone, made of "),
        "{}",
        needs.why
    );
    // With no test of its head (the record its generator made there gone), the land refuses it for
    // its tests alone: no review is missing.
    unrecorded(&r);
    let host = Host::new(&r, &bare);
    let orch = r.board.session("orchestrator");
    let (_, refused) = landed(&r, &made_as.slug, &orch, &host);
    let refused = refused.unwrap_err();
    assert!(refused.contains("tests"), "{refused}");
    assert!(!refused.contains("review"), "{refused}");
    assert!(!host.verbs().contains(&"merge".to_string()));
    assert_eq!(head(&bare, "main"), tip);
    // Where it stands: not current, and not being made.
    let standing = regenerate::status(&r.env(&r.root)).unwrap();
    assert!(!standing.current && !standing.making, "{}", standing.line);
    assert!(
        standing.line.contains(&format!(
            "awaiting delivery by pull request as {}",
            made_as.slug
        )),
        "{}",
        standing.line
    );
}

#[test]
fn one_input_key_is_generated_once_however_often_it_is_asked_and_main_moves() {
    let (r, _bare) = generating(true);
    round(&r, None).1.unwrap();
    let first = pending(&r).unwrap();
    assert_eq!(made(&r), 1);
    // Asked again on the same tip: the tip it finished with.
    let (_, again) = round(&r, None);
    assert!(again.unwrap().contains("awaiting delivery"), "said again");
    assert_eq!(made(&r), 1);
    // Main moves with no source of the bundle's: the same key, nothing made, the same task.
    let moved = on_main(&r, "sim/other.gd", "extends Node\n");
    let (said, result) = round(&r, None);
    assert_eq!(
        result.unwrap(),
        format!(
            "the bundle: made of main at {}, awaiting delivery by pull request as {slug}, which \
             the host merges once its stamps stand: nothing is made again of the same inputs",
            &first.tip[..7],
            slug = first.slug
        ),
        "{said}"
    );
    assert_eq!(made(&r), 1);
    assert_eq!(pending(&r).unwrap(), first);
    assert_eq!(head(&r.root, "main"), moved);
    assert_eq!(r.board.store.tasks(None).unwrap().len(), 1, "one task");
}

#[test]
fn its_outputs_alone_land_on_the_test_made_again_at_the_head_with_no_reviewer_and_no_assessor() {
    let (r, bare) = generating(true);
    round(&r, None).1.unwrap();
    let made_as = pending(&r).unwrap();
    let slug = made_as.slug.as_str();
    // What its generator recorded when made again at the head, for its task, by the board's own
    // recorder: the one test its land stands on.
    assert_eq!(again(&r), [slug]);
    let tested: Vec<(String, Option<String>)> = (recorded::runs(&work(&r)).into_iter())
        .filter(|run| run.task.as_deref() == Some(slug))
        .map(|run| (run.label, run.commit))
        .collect();
    assert_eq!(
        tested,
        [("just bundle-check".to_string(), Some(made_as.head.clone()))]
    );
    let host = Host::new(&r, &bare);
    let orch = r.board.session("orchestrator");
    let (said, result) = landed(&r, slug, &orch, &host);
    let line = result.unwrap_or_else(|why| panic!("{why}\n{said}"));
    let squash = head(&bare, "main");
    assert!(
        line.starts_with(&format!("landed {slug} on main at {}", &squash[..12])),
        "{line}"
    );
    assert_eq!(
        host.verbs(),
        ["publish", "arm", "merge", "result", "landed"]
    );
    let published = host.request("publish");
    assert_eq!(published["snapshot"]["eligible"], true);
    // Landed by its tests alone: no approve, and the land says the needs it stood on.
    let thread = r.board.store.thread(slug).unwrap();
    let verdicts: Vec<&str> = (thread.iter())
        .filter(|m| m.kind == "verdict")
        .map(|m| m.text.as_str())
        .collect();
    assert_eq!(verdicts.len(), 1, "{verdicts:?}");
    assert!(
        verdicts[0].contains(&format!("its needs (tests) stood at {}", made_as.head)),
        "{verdicts:?}"
    );
    assert_eq!(git(&r.root, &["show", "main:gen/out.txt"]), "a");
    assert_eq!(status(&r, slug), "done");
}

#[test]
fn a_generator_that_does_not_make_again_what_it_made_is_red_and_nothing_is_filed() {
    let r = Repo::new();
    write(&r.root, "src/a.txt", "a\n");
    git(&r.root, &["add", "src"]);
    // Each run writes what it was made for into its output, as a build that differs each time.
    let manifest = format!(
        "{DELIVERS}generators = [{{ name = \"the bundle\", outputs = \"gen/\", command = [\"sh\", \
         \"-c\", \"mkdir -p gen && cat src/*.txt > gen/out.txt && echo x$TASKS_TASK >> \
         gen/out.txt\"] }}]\n"
    );
    project_file(&r, &manifest);
    remote(&r);
    let tip = head(&r.root, "main");
    let (said, result) = round(&r, None);
    let line = result.unwrap_or_else(|why| panic!("{why}\n{said}"));
    assert!(
        line.contains(&format!(
            "the generator the bundle made again at the commit made of main at {} changed \
             gen/out.txt: it does not make what it made, and nothing was filed",
            &tip[..7]
        )),
        "{line}\n{said}"
    );
    assert!(pending(&r).is_none());
    assert_eq!(
        git(
            &r.root,
            &[
                "for-each-ref",
                "--format=%(refname)",
                "refs/heads/generated"
            ]
        ),
        ""
    );
    let red = r.board.store.get(regenerate::RED).unwrap();
    assert!(
        r.board
            .store
            .tasks(None)
            .unwrap()
            .iter()
            .all(|t| t.slug == red.slug),
        "only its red is filed"
    );
}

#[test]
fn a_generator_that_fails_at_the_commit_it_made_is_red_and_nothing_is_filed() {
    let r = Repo::new();
    write(&r.root, "src/a.txt", "a\n");
    git(&r.root, &["add", "src"]);
    // It makes the bundle of the tip, and fails where it is made for a task.
    let manifest = format!(
        "{DELIVERS}generators = [{{ name = \"the bundle\", outputs = \"gen/\", command = [\"sh\", \
         \"-c\", \"mkdir -p gen && cat src/*.txt > gen/out.txt && [ -z \\\"$TASKS_TASK\\\" ]\"] \
         }}]\n"
    );
    project_file(&r, &manifest);
    remote(&r);
    let tip = head(&r.root, "main");
    let (said, result) = round(&r, None);
    let line = result.unwrap_or_else(|why| panic!("{why}\n{said}"));
    assert!(
        line.starts_with(&format!(
            "the generator the bundle failed made again at the commit made of main at {}; its \
             output is in ",
            &tip[..7]
        )),
        "{line}\n{said}"
    );
    assert!(pending(&r).is_none());
    let slugs: Vec<String> = (r.board.store.tasks(None).unwrap().into_iter())
        .map(|task| task.slug)
        .collect();
    assert_eq!(slugs, [regenerate::RED]);
}

#[test]
fn a_generator_that_records_no_test_at_the_commit_it_made_is_red_and_nothing_is_filed() {
    let r = Repo::new();
    write(&r.root, "src/a.txt", "a\n");
    git(&r.root, &["add", "src"]);
    // It makes the bundle, again for the task too, and records nothing: as a project's check runs
    // unrecorded when the recorder does not answer it in time (`tools/record.sh`'s probe).
    let manifest = format!(
        "{DELIVERS}generators = [{{ name = \"the bundle\", outputs = \"gen/\", command = [\"sh\", \
         \"-c\", \"mkdir -p gen && cat src/*.txt > gen/out.txt\"] }}]\n"
    );
    project_file(&r, &manifest);
    remote(&r);
    let tip = head(&r.root, "main");
    let (said, result) = round(&r, None);
    let line = result.unwrap_or_else(|why| panic!("{why}\n{said}"));
    let named = format!(
        "the generators made again at the commit made of main at {} recorded no green test of \
         generated/outputs-at-{}-",
        &tip[..7],
        &tip[..12]
    );
    assert!(line.starts_with(&named), "{line}\n{said}");
    assert!(
        line.contains(" there (No build or test recorded for it at ")
            && line.ends_with("): its tests would never stand, and nothing was filed"),
        "{line}"
    );
    assert!(pending(&r).is_none());
    let slugs: Vec<String> = (r.board.store.tasks(None).unwrap().into_iter())
        .map(|task| task.slug)
        .collect();
    assert_eq!(slugs, [regenerate::RED]);
}

/// A FIFO the bundle's check, made again for a task, holds open while it waits for a line: its
/// recorder holds its lease until then. Dropped, it lets the check go, so no check outlives the
/// test.
struct Held(PathBuf);

impl Held {
    fn at(path: PathBuf) -> Held {
        fifo(&path);
        Held(path)
    }

    /// The check let go: a line written to its FIFO, where it holds it open; else nothing waits.
    fn release(&self) {
        use std::io::Write as _;
        use std::os::unix::fs::OpenOptionsExt as _;
        // Never blocking: with no check holding it, the open is refused and nothing is to let go.
        let opened = (fs::OpenOptions::new().write(true))
            .custom_flags(libc::O_NONBLOCK)
            .open(&self.0);
        if let Ok(mut fifo) = opened {
            fifo.write_all(b"go\n").unwrap();
        }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        self.release();
    }
}

fn fifo(path: &Path) {
    use crate::children::Child as _;
    let made = symphony_board::sys::output(symphony_board::sys::Command::of("mkfifo").arg(path));
    assert!(made.unwrap().status.success(), "mkfifo {}", path.display());
}

#[test]
fn a_round_whose_recorder_had_not_written_its_end_is_stopped_and_the_next_one_lands_as_usual() {
    let r = Repo::new();
    write(&r.root, "src/a.txt", "a\n");
    git(&r.root, &["add", "src"]);
    let held = Held::at(r.dir.join("held"));
    let started = r.dir.join("started");
    fifo(&started);
    // Made again for a task while `held` is there, its check runs in a process group of its own,
    // which the land does not end with the generator's, and holds its recorder's lease until the
    // test lets it go: a recorder past the regenerator's wait, as on a loaded machine. The generator
    // returns once that check runs, its lease taken, or once its recorder ended without running it.
    // Without `held`, it records its check as `manifest`'s does.
    let script = r.dir.join("bundle.sh");
    let (scale, times) = SCALED;
    fs::write(
        &script,
        format!(
            "echo made $TASKS_TASK >> '{made}'\n\
             mkdir -p gen && cat src/*.txt > gen/out.txt || exit 1\n\
             [ -n \"$TASKS_TASK\" ] || exit 0\n\
             if [ -p '{held}' ]; then\n\
             \x20 set -m\n\
             \x20 {{ {scale}={times} \"$BUNDLE_TASKS\" run --phase test --label 'just bundle-check' \
             -- sh -c 'exec 3<>\"$1\"; echo held > \"$2\"; read -r go <&3' check '{held}' \
             '{started}'; echo ended 1<>'{started}'; }} </dev/null >/dev/null 2>&1 &\n\
             \x20 read -r check < '{started}'\n\
             \x20 [ \"$check\" = held ]\n\
             else\n\
             \x20 \"$BUNDLE_TASKS\" run --phase test --label 'just bundle-check' -- true\n\
             fi\n",
            made = r.dir.join("made").display(),
            held = held.0.display(),
            started = started.display(),
        ),
    )
    .unwrap();
    project_file(
        &r,
        &format!(
            "{DELIVERS}generators = [{{ name = \"the bundle\", outputs = \"gen/\", command = \
             [\"sh\", \"{}\"] }}]\n",
            script.display()
        ),
    );
    let bare = remote(&r);
    let tip = head(&r.root, "main");

    // The regenerator waits its recorder's own bound for the check's end (no scratch board's
    // scale), which the check outlives whatever the machine's load.
    let mut out = Vec::new();
    let unscaled = landing(&r, &[(BUNDLE_TASKS, env!("CARGO_BIN_EXE_tasks"))]);
    let result = regenerate::run_by(&r.board.store, &unscaled, &mut out, None);
    let said = String::from_utf8(out).unwrap();
    let line = result.expect_err(&said);
    let first = again(&r);
    assert_eq!(first.len(), 1, "{first:?}");
    assert!(first[0].starts_with(&format!("{}{}-", regenerate::SLUGS, &tip[..12])));
    assert!(
        line.starts_with(&format!(
            "the generators made again at the commit made of main at {} recorded no green test \
             of {} there (",
            &tip[..7],
            first[0]
        )) && line.ends_with(
            "; a recorder of it had not written its end): nothing was filed, and the next round \
             makes it again"
        ),
        "{line}\n{said}"
    );
    // Stopped, never red: nothing filed, not even a red, and no branch made.
    assert!(pending(&r).is_none());
    assert!(r.board.store.tasks(None).unwrap().is_empty());
    let branches = [
        "for-each-ref",
        "--format=%(refname)",
        "refs/heads/generated",
    ];
    assert_eq!(git(&r.root, &branches), "");

    // The check let go, its recorder writes its end; the next round makes the tip again, for a
    // task of its own, and that one lands as usual on the test its generator recorded.
    held.release();
    let backstop = test_time::backstop(Duration::from_secs(60));
    assert!(recorded::ended(&work(&r), |_| true, backstop));
    fs::remove_file(&held.0).unwrap();
    let (said, result) = round(&r, None);
    let line = result.unwrap_or_else(|why| panic!("{why}\n{said}"));
    let made_as = pending(&r).unwrap();
    let slug = made_as.slug.as_str();
    assert!(
        line.contains(&format!("awaiting delivery by pull request as {slug}")),
        "{line}"
    );
    assert_eq!(again(&r), [first[0].as_str(), slug]);
    let slugs: Vec<String> = (r.board.store.tasks(None).unwrap().into_iter())
        .map(|task| task.slug)
        .collect();
    assert_eq!(slugs, [slug]);
    let host = Host::new(&r, &bare);
    let orch = r.board.session("orchestrator");
    let (said, result) = landed(&r, slug, &orch, &host);
    let line = result.unwrap_or_else(|why| panic!("{why}\n{said}"));
    assert!(
        line.starts_with(&format!("landed {slug} on main at ")),
        "{line}"
    );
    assert_eq!(git(&r.root, &["show", "main:gen/out.txt"]), "a");
    assert_eq!(status(&r, slug), "done");
    assert!(r.board.store.get(regenerate::RED).is_err());
}

#[test]
fn an_assessment_of_the_head_is_never_overwritten_by_a_later_round() {
    let (r, _bare) = generating(true);
    round(&r, None).1.unwrap();
    let made_as = pending(&r).unwrap();
    // An assessor of the head adds `review`: the stamps only rise, and a later round keeps them.
    let assessor = r.board.session("reviewer");
    assess(
        &r,
        &made_as.slug,
        &assessor,
        &["tests", "review"],
        &made_as.head,
    );
    let (said, result) = round(&r, None);
    assert!(result.unwrap().contains("awaiting delivery"), "{said}");
    let needs = r.board.store.get(&made_as.slug).unwrap().needs().unwrap();
    assert_eq!(
        (needs.stamps, needs.by),
        (vec!["tests".to_string(), "review".to_string()], assessor)
    );
    assert_eq!((made(&r), again(&r).len()), (1, 1));
}

#[test]
fn the_land_delivers_it_as_generated_and_the_next_round_finds_the_default_branch_current() {
    let (r, bare) = generating(true);
    let (made_as, orch) = assessed(&r);
    // The host's default branch moved meanwhile, by no source of the bundle's: its key is read
    // again there, and what was made is still what the generators make of it.
    let moved = on_main(&r, "sim/other.gd", "extends Node\n");
    let host = Host::new(&r, &bare);
    let (said, result) = landed(&r, &made_as.slug, &orch, &host);
    let line = result.unwrap_or_else(|why| panic!("{why}\n{said}"));
    let squash = head(&bare, "main");
    assert!(
        line.starts_with(&format!(
            "landed {} on main at {}",
            made_as.slug,
            &squash[..12]
        )),
        "{line}"
    );
    assert_eq!(
        host.verbs(),
        ["publish", "arm", "merge", "result", "landed"]
    );
    assert_eq!(host.request("merge")["method"], "squash");
    let receipt = Receipt::read(&lands(&r), &made_as.slug).unwrap();
    assert_eq!(receipt.operation, "generated");
    assert_eq!(
        (receipt.head, receipt.parent),
        (made_as.head.clone(), moved)
    );
    // The checkout follows the host, which holds the bundle and what main gained.
    assert_eq!(head(&r.root, "main"), squash);
    assert_eq!(git(&r.root, &["show", "main:gen/out.txt"]), "a");
    assert_eq!(git(&r.root, &["show", "main:sim/other.gd"]), "extends Node");
    assert_eq!(status(&r, &made_as.slug), "done");
    // The round a land starts: nothing to make, nothing pending, no second task.
    let (said, result) = round(&r, None);
    assert_eq!(
        result.unwrap(),
        format!("the bundle: current on main at {}", &squash[..7]),
        "{said}"
    );
    assert!(
        said.contains(&format!("{} was delivered as", made_as.slug)),
        "{said}"
    );
    assert_eq!(made(&r), 1);
    assert!(pending(&r).is_none());
    assert!(regenerate::status(&r.env(&r.root)).unwrap().current);
    assert_eq!(r.board.store.tasks(None).unwrap().len(), 1);
}

#[test]
fn a_stale_one_is_refused_by_the_land_before_anything_is_published() {
    for key in [true, false] {
        let (r, bare) = generating(key);
        let (made_as, orch) = assessed(&r);
        // A source of the bundle's landed since: what was made is not what main makes now.
        let moved = on_main(&r, "src/b.txt", "b\n");
        let host = Host::new(&r, &bare);
        let (said, result) = landed(&r, &made_as.slug, &orch, &host);
        let refused = result.unwrap_err();
        assert!(
            refused.starts_with(&format!(
                "{} is stale: it was made of main at {}, origin/main is at {} and ",
                made_as.slug,
                &made_as.tip[..7],
                &moved[..7]
            )) && refused.ends_with("; nothing published"),
            "{refused}\n{said}"
        );
        assert!(host.verbs().is_empty(), "{:?}", host.verbs());
        assert_eq!(head(&bare, "main"), moved);
        assert!(Receipt::read(&lands(&r), &made_as.slug).is_none());
        assert_ne!(status(&r, &made_as.slug), "done");
    }
}

#[test]
fn inputs_that_changed_cancel_its_task_tell_its_pull_request_and_make_the_newest_tip() {
    let (r, bare) = generating(true);
    let (first, orch) = assessed(&r);
    // Bound to a pull request whose merge the host refused.
    let host = Host::new(&r, &bare).merging(Merges::Refuses("checks"));
    landed(&r, &first.slug, &orch, &host).1.unwrap_err();
    assert!(
        Journal::read(&lands(&r), &first.slug)
            .unwrap()
            .binding
            .is_some()
    );
    let asked = host.verbs().len();
    let moved = on_main(&r, "src/b.txt", "b\n");
    let (said, result) = round(&r, Some(&host));
    let second = pending(&r).unwrap();
    assert!(result.unwrap().contains(&second.slug), "{said}");
    assert_ne!(second.slug, first.slug);
    assert_eq!((second.tip.as_str(), made(&r)), (moved.as_str(), 2));
    assert_eq!(
        git(&r.root, &["show", &format!("{}:gen/out.txt", second.head)]),
        "a\nb"
    );
    // The first is cancelled, saying why, and its pull request's checks no longer pass.
    assert_eq!(status(&r, &first.slug), "cancelled");
    assert!(
        (r.board.said(&first.slug).iter())
            .any(|line| line.contains("what it delivers is stale: main is at")),
        "{:?}",
        r.board.said(&first.slug)
    );
    assert_eq!(host.verbs()[asked..], ["result", "publish"]);
    assert_eq!(host.request("publish")["snapshot"]["eligible"], false);
    assert_eq!(status(&r, &second.slug), "review");
}

#[test]
fn a_generator_with_no_key_is_made_again_once_any_other_path_changed() {
    let (r, _bare) = generating(false);
    round(&r, None).1.unwrap();
    let first = pending(&r).unwrap();
    on_main(&r, "sim/other.gd", "extends Node\n");
    round(&r, None).1.unwrap();
    assert_eq!(made(&r), 2);
    assert_ne!(pending(&r).unwrap().slug, first.slug);
    assert_eq!(status(&r, &first.slug), "cancelled");
}

#[test]
fn a_merge_asked_for_is_never_superseded_and_a_delivery_not_followed_here_is_waited_for() {
    let (r, bare) = generating(true);
    let (made_as, orch) = assessed(&r);
    // The merge's answer is lost and so is the reading after it: asked for, its result unknown.
    let host = Host::new(&r, &bare).losing(&["merge", "result"]);
    landed(&r, &made_as.slug, &orch, &host).1.unwrap_err();
    assert_eq!(
        Journal::read(&lands(&r), &made_as.slug).unwrap().stage,
        Stage::MergeRequested
    );
    // Main moves here with a new source: the round supersedes nothing the host may hold.
    write(&r.root, "src/b.txt", "b\n");
    git(&r.root, &["add", "-A"]);
    git(&r.root, &["commit", "-qm", "a source, here alone"]);
    let (said, result) = round(&r, None);
    assert!(result.unwrap().contains("awaiting delivery"), "{said}");
    assert_eq!(
        (made(&r), status(&r, &made_as.slug).as_str()),
        (1, "review")
    );
    // The land run again proves the commit; the checkout, which diverged, cannot follow it yet.
    let refused = landed(&r, &made_as.slug, &orch, &host).1.unwrap_err();
    assert!(refused.contains("reconciliation pending"), "{refused}");
    let (_, result) = round(&r, None);
    let line = result.unwrap();
    assert!(
        line.contains("which main here does not hold yet") && line.contains(&made_as.slug),
        "{line}"
    );
    assert_eq!(made(&r), 1);
    assert_eq!(pending(&r).unwrap(), made_as);
}

#[test]
fn a_head_that_is_not_what_the_regenerator_made_is_refused_by_name() {
    let (r, bare) = generating(true);
    let (made_as, orch) = assessed(&r);
    let branch = format!("refs/heads/{}", made_as.slug);
    let host = Host::new(&r, &bare);
    let refused = |r: &Repo| {
        let assessor = r.board.session("reviewer");
        let tip = head(&r.root, &branch);
        assess(r, &made_as.slug, &assessor, &[], &tip);
        landed(r, &made_as.slug, &orch, &host).1.unwrap_err()
    };
    let keep = |pending: &Pending| pending.write(&lands(&r)).unwrap();
    // A commit of somebody's on its branch: not the commit made.
    let tree = head(&r.root, &format!("{}^{{tree}}", made_as.head));
    let more = git(
        &r.root,
        &["commit-tree", &tree, "-p", &made_as.head, "-m", "more"],
    );
    git(&r.root, &["update-ref", &branch, &more]);
    let line = refused(&r);
    assert!(
        line.ends_with(&format!(
            "'s head {} is not the commit the regenerator made ({})",
            &more[..7],
            &made_as.head[..7]
        )),
        "{line}"
    );
    // The record made to name it: two commits past the tip, not one on it.
    keep(&Pending {
        head: more.clone(),
        ..made_as.clone()
    });
    let line = refused(&r);
    assert!(
        line.ends_with(&format!(
            "is not one commit on {}, which origin/main holds",
            &made_as.tip[..7]
        )),
        "{line}"
    );
    // One commit on the tip that changes a source beside the outputs.
    let wt = r.add("stray", None, &made_as.tip);
    write(&wt, "gen/out.txt", "a\n");
    write(&wt, "src/a.txt", "changed\n");
    git(&wt, &["add", "-A"]);
    git(&wt, &["commit", "-qm", "outputs, and a source"]);
    let stray = head(&wt, "HEAD");
    git(&r.root, &["update-ref", &branch, &stray]);
    keep(&Pending {
        head: stray,
        ..made_as.clone()
    });
    let line = refused(&r);
    assert!(
        line.ends_with("changes src/a.txt, outside the generators' outputs"),
        "{line}"
    );
    // A generator the project no longer has made it.
    git(&r.root, &["update-ref", &branch, &made_as.head]);
    let mut renamed = made_as.clone();
    renamed.made[0].generator = "another".into();
    keep(&renamed);
    let line = refused(&r);
    assert!(
        line.contains("the project's generators are not the ones that made it"),
        "{line}"
    );
    assert!(host.verbs().is_empty(), "{:?}", host.verbs());
}

#[test]
fn a_task_no_round_made_is_never_delivered_as_generated() {
    let (r, bare) = generating(true);
    round(&r, None).1.unwrap();
    // An ordinary task that writes a generator's outputs is refused as it was.
    let (people, _, tip) = in_review(&r, SLUG, "gen/out.txt");
    assess(&r, SLUG, &people.assessor, &[], &tip);
    let host = Host::new(&r, &bare);
    let refused = landed(&r, SLUG, &people.orch, &host).1.unwrap_err();
    assert!(
        refused.contains("changes 1 generated path (gen/out.txt)"),
        "{refused}"
    );
}

/// A round stopped right after it kept its record: a branch named `generated` is in the way of
/// every branch under it, so the ref cannot be made. The record, and the repository.
fn cut_after_the_record() -> (Repo, PathBuf, Pending) {
    let (r, bare) = generating(true);
    let tip = head(&r.root, "main");
    git(&r.root, &["update-ref", "refs/heads/generated", &tip]);
    let stopped = round(&r, None).1.unwrap_err();
    assert!(stopped.contains("update-ref"), "{stopped}");
    git(&r.root, &["update-ref", "-d", "refs/heads/generated"]);
    let kept = pending(&r).unwrap();
    assert_eq!(made(&r), 1);
    assert!(r.board.store.get(&kept.slug).is_err(), "no task yet");
    (r, bare, kept)
}

/// The next run after a cut: it files what the first made, once, and makes nothing.
fn assert_filed_once(r: &Repo, kept: &Pending) {
    let (said, result) = round(r, None);
    assert!(result.unwrap().contains("awaiting delivery"), "{said}");
    assert_eq!(made(r), 1, "{said}");
    assert_eq!(pending(r).as_ref(), Some(kept));
    assert_eq!(
        head(&r.root, &format!("refs/heads/{}", kept.slug)),
        kept.head
    );
    assert_eq!(status(r, &kept.slug), "review");
    assert_eq!(r.board.store.tasks(None).unwrap().len(), 1);
    // And once more changes nothing.
    round(r, None).1.unwrap();
    assert_eq!((made(r), r.board.store.tasks(None).unwrap().len()), (1, 1));
}

#[test]
fn a_round_cut_after_its_record_files_what_it_made_and_makes_nothing_again() {
    let (r, _bare, kept) = cut_after_the_record();
    assert!(!regenerate::status(&r.env(&r.root)).unwrap().current);
    assert_filed_once(&r, &kept);
}

#[test]
fn a_round_cut_after_its_branch_or_its_task_goes_on_from_there() {
    use symphony_board::NewTask;
    // The branch made, no task.
    let (r, _bare, kept) = cut_after_the_record();
    let branch = format!("refs/heads/{}", kept.slug);
    git(&r.root, &["update-ref", &branch, &kept.head]);
    assert_filed_once(&r, &kept);
    // The task filed, not claimed.
    let (r, _bare, kept) = cut_after_the_record();
    let store = &r.board.store;
    let filer = r.board.session("filer");
    store
        .create(&NewTask::new(&kept.slug, "Regenerate", &filer))
        .unwrap();
    git(
        &r.root,
        &[
            "update-ref",
            &format!("refs/heads/{}", kept.slug),
            &kept.head,
        ],
    );
    assert_filed_once(&r, &kept);
    // Claimed, not yet in review, the session that claimed it gone.
    let (r, _bare, kept) = cut_after_the_record();
    let store = &r.board.store;
    let filer = r.board.session("filer");
    store
        .create(&NewTask::new(&kept.slug, "Regenerate", &filer))
        .unwrap();
    store.claim(&kept.slug, &filer).unwrap();
    git(
        &r.root,
        &[
            "update-ref",
            &format!("refs/heads/{}", kept.slug),
            &kept.head,
        ],
    );
    assert_filed_once(&r, &kept);
}

#[test]
fn the_host_merging_onto_a_base_that_gained_an_input_is_never_taken_as_current() {
    let (r, bare) = generating(true);
    let (first, orch) = assessed(&r);
    // The last reading here finds the inputs it was made of; a source lands on the host between
    // that and the host's own merge, which no check here pins.
    let host = Host::new(&r, &bare).before("merge", || {
        on_main(&r, "src/b.txt", "b\n");
    });
    landed(&r, &first.slug, &orch, &host).1.unwrap();
    let squash = head(&bare, "main");
    let receipt = Receipt::read(&lands(&r), &first.slug).unwrap();
    assert_ne!(receipt.parent, first.tip);
    assert_eq!(receipt.operation, "generated");
    // What main holds is the bundle of one source beside two: delivered, and stale.
    assert_eq!(git(&r.root, &["show", "main:gen/out.txt"]), "a");
    let standing = regenerate::status(&r.env(&r.root)).unwrap();
    assert!(!standing.current, "{}", standing.line);
    // The round the land starts says so and makes the newest tip, as a task of its own.
    let (said, result) = round(&r, None);
    assert!(
        said.contains(&format!(
            "{} was delivered as {}, onto {} where ",
            first.slug,
            &squash[..7],
            &receipt.parent[..7]
        )) && said
            .contains("what main holds of them is stale, and is made again of the newest tip"),
        "{said}"
    );
    let second = pending(&r).unwrap();
    assert!(result.unwrap().contains(&second.slug));
    assert_eq!((second.tip.as_str(), made(&r)), (squash.as_str(), 2));
    assert_eq!(
        git(&r.root, &["show", &format!("{}:gen/out.txt", second.head)]),
        "a\nb"
    );
    assert!(!regenerate::status(&r.env(&r.root)).unwrap().current);
}

#[test]
fn a_pull_request_that_could_not_be_told_is_told_by_a_later_round() {
    let (r, bare) = generating(true);
    let (first, orch) = assessed(&r);
    let host = Host::new(&r, &bare).merging(Merges::Refuses("checks"));
    landed(&r, &first.slug, &orch, &host).1.unwrap_err();
    on_main(&r, "src/b.txt", "b\n");
    // The host gives no answer while the round cancels the task: it is cancelled all the same,
    // and nothing says its pull request is blocked.
    let deaf = Host::new(&r, &bare).losing(&["result"]);
    let (said, result) = round(&r, Some(&deaf));
    result.unwrap();
    assert_eq!(status(&r, &first.slug), "cancelled");
    assert!(
        said.contains("was not told its evidence no longer stands")
            && said.contains("its checks may still pass; the next round tells it"),
        "{said}"
    );
    let named = fs::read_to_string(lands(&r).join(WITHDRAWN)).unwrap();
    assert_eq!(named, first.slug);
    // A later round, of the same tip or another, tells it, once.
    let asked = host.verbs().len();
    round(&r, Some(&host)).1.unwrap();
    assert_eq!(host.verbs()[asked..], ["result", "publish"]);
    assert_eq!(host.request("publish")["snapshot"]["eligible"], false);
    assert_eq!(host.request("publish")["slug"], first.slug.as_str());
    assert!(!lands(&r).join(WITHDRAWN).exists());
    assert_eq!(made(&r), 2);
}

#[test]
fn a_key_seen_before_is_made_again_once_the_outputs_are_another_keys() {
    let (r, bare) = generating(true);
    let deliver = |r: &Repo| {
        let (made_as, orch) = assessed(r);
        let host = Host::new(r, &bare);
        landed(r, &made_as.slug, &orch, &host).1.unwrap();
        round(r, None).1.unwrap();
        assert!(pending(r).is_none());
    };
    deliver(&r);
    on_main(&r, "src/b.txt", "b\n");
    deliver(&r);
    assert_eq!(made(&r), 2);
    // The first key again, over the second's outputs: made, and delivered, a third time.
    git(&r.root, &["rm", "-q", "src/b.txt"]);
    git(&r.root, &["commit", "-qm", "back to one source"]);
    git(&r.root, &["push", "-q", "origin", "main"]);
    deliver(&r);
    assert_eq!(made(&r), 3);
    assert_eq!(git(&r.root, &["show", "main:gen/out.txt"]), "a");
    assert!(regenerate::status(&r.env(&r.root)).unwrap().current);
}

#[test]
fn a_land_of_a_delivered_task_run_again_starts_the_regenerator_it_never_started() {
    let (r, bare) = generating(true);
    let (people, wt, _) = in_review(&r, SLUG, "sim/jump.gd");
    write(&wt, "src/b.txt", "b\n");
    git(&wt, &["add", "-A"]);
    git(&wt, &["commit", "-qm", "a source of the bundle's"]);
    let tip = head(&wt, "HEAD");
    assess(&r, SLUG, &people.assessor, &[], &tip);
    let host = Host::new(&r, &bare);
    // Delivered and closed, its journal gone, by a land that started no regenerator.
    landed(&r, SLUG, &people.orch, &host).1.unwrap();
    assert!(!Journal::path(&lands(&r), SLUG).exists());
    let squash = head(&bare, "main");
    let vars = [
        (RECIPE, "1"),
        ("TASKS_REGENERATE", "on"),
        ("TASKS_BIN", env!("CARGO_BIN_EXE_tasks")),
        (BUNDLE_TASKS, env!("CARGO_BIN_EXE_tasks")),
        SCALED,
    ];
    let thread = r.board.said(SLUG);
    let again = Host::new(&r, &bare);
    let (said, result) = landed_with(&r, SLUG, &people.orch, &again, &vars);
    // It answers as any land of a landed task does, posting nothing.
    assert_eq!(
        result.unwrap(),
        format!(
            "{SLUG} landed already, at {}: nothing to land",
            &squash[..7]
        )
    );
    assert_eq!(r.board.said(SLUG), thread, "nothing on the thread");
    assert!(again.verbs().is_empty(), "nothing asked of the host");
    assert!(
        said.contains(&format!(
            "land {SLUG}: delivered already; the regenerator makes the bundle in the background"
        )),
        "{said}"
    );
    started_and_filed(&r);
    assert_eq!(
        (pending(&r).unwrap().tip.as_str(), made(&r)),
        (squash.as_str(), 1)
    );
    assert_eq!(landings(&r, SLUG).len(), 1);
}

/// Wait for the regenerator a land started detached to file what it made.
fn started_and_filed(r: &Repo) {
    let log = lands(r).join("regenerate.log");
    let waited = test_time::until_true(
        "the regenerator the land started files what it made",
        test_time::backstop(Duration::from_secs(60)),
        || {
            (fs::read_to_string(&log).unwrap_or_default().lines())
                .any(|line| line.contains("nothing committed to main"))
        },
    );
    waited.unwrap_or_else(|stall| {
        panic!("{stall}: {}", fs::read_to_string(&log).unwrap_or_default())
    });
}

#[test]
fn a_task_somebody_cancelled_is_not_filed_again_while_its_inputs_stay() {
    let (r, _bare) = generating(true);
    round(&r, None).1.unwrap();
    let made_as = pending(&r).unwrap();
    let orch = r.board.session("orchestrator");
    let store = &r.board.store;
    let _ = store.take_role(&made_as.slug, &orch, "orchestrator");
    store.move_to(&made_as.slug, "cancelled", &orch).unwrap();
    on_main(&r, "sim/other.gd", "extends Node\n");
    let line = round(&r, None).1.unwrap();
    assert!(
        line.contains(
            "was cancelled: nothing is made again until what the generators are made of changes"
        ),
        "{line}"
    );
    assert_eq!((made(&r), store.tasks(None).unwrap().len()), (1, 1));
    // Its inputs change: the newest tip is made, as a task of its own.
    on_main(&r, "src/b.txt", "b\n");
    round(&r, None).1.unwrap();
    assert_eq!((made(&r), store.tasks(None).unwrap().len()), (2, 2));
}

/// A land of a task changing a source of the bundle's, delivered, its journal put back where a
/// run killed right after it wrote `Dispatching` left it: what follows a land never started.
#[test]
fn a_land_cut_before_it_started_the_regenerator_loses_no_output_and_makes_none_twice() {
    let (r, bare) = generating(true);
    let (people, wt, _) = in_review(&r, SLUG, "sim/jump.gd");
    write(&wt, "src/b.txt", "b\n");
    git(&wt, &["add", "-A"]);
    git(&wt, &["commit", "-qm", "a source of the bundle's"]);
    let tip = head(&wt, "HEAD");
    assess(&r, SLUG, &people.assessor, &[], &tip);
    let host = Host::new(&r, &bare);
    // This board starts no regenerator unless told to: the land's own start is the one cut.
    landed(&r, SLUG, &people.orch, &host).1.unwrap();
    let squash = head(&bare, "main");
    assert!(pending(&r).is_none() && made(&r) == 0);
    let receipt = Receipt::read(&lands(&r), SLUG).unwrap();
    Journal {
        slug: SLUG.into(),
        operation: "task".into(),
        stage: Stage::Dispatching,
        head: receipt.head,
        base_observed: String::new(),
        revision: String::new(),
        title: String::new(),
        body: String::new(),
        by: people.orch.clone(),
        closes: vec!["review".into()],
        stood: String::new(),
        binding: Some(symphony_board::land::delivery::Binding {
            repository: 7,
            name: "owner/name".into(),
            pull: 3,
            url: String::new(),
        }),
        squash: Some(squash.clone()),
        held: None,
        import: None,
        green: None,
        armed: false,
    }
    .write(&lands(&r))
    .unwrap();
    // The land run again starts nothing of the land's twice, and the regenerator, which is safe to.
    let vars = [
        (RECIPE, "1"),
        ("TASKS_REGENERATE", "on"),
        ("TASKS_BIN", env!("CARGO_BIN_EXE_tasks")),
        (BUNDLE_TASKS, env!("CARGO_BIN_EXE_tasks")),
        SCALED,
    ];
    let (said, result) = landed_with(&r, SLUG, &people.orch, &host, &vars);
    result.unwrap();
    assert!(said.contains("is not started twice"), "{said}");
    assert!(
        said.contains(&format!(
            "land {SLUG}: the regenerator makes the bundle in the background"
        )),
        "{said}"
    );
    assert_eq!(landings(&r, SLUG).len(), 1);
    started_and_filed(&r);
    let made_as = pending(&r).unwrap();
    assert_eq!((made_as.tip.as_str(), made(&r)), (squash.as_str(), 1));
    assert_eq!(
        git(&r.root, &["show", &format!("{}:gen/out.txt", made_as.head)]),
        "a\nb"
    );
    // Any later start, a land's or this one again: the same record, nothing made, one task.
    let (_, again) = round(&r, None);
    assert!(again.unwrap().contains("awaiting delivery"));
    assert_eq!(made(&r), 1);
    assert_eq!(pending(&r).unwrap(), made_as);
}

#[test]
fn a_later_round_alone_makes_what_a_land_that_started_none_left_behind() {
    let (r, bare) = generating(true);
    let (first, orch) = assessed(&r);
    let host = Host::new(&r, &bare);
    // Delivered by a land that started no regenerator, then a source lands the same way.
    landed(&r, &first.slug, &orch, &host).1.unwrap();
    let moved = {
        git(&r.root, &["pull", "-q", "--ff-only", "origin", "main"]);
        on_main(&r, "src/b.txt", "b\n")
    };
    // No list of builds is kept: the default branch's ref and the keys passed on are all it reads.
    let (said, result) = round(&r, None);
    let second = pending(&r).unwrap();
    assert!(result.unwrap().contains(&second.slug), "{said}");
    assert_eq!((second.tip.as_str(), made(&r)), (moved.as_str(), 2));
    assert_ne!(second.slug, first.slug);
}

#[test]
fn with_no_delivery_key_a_round_commits_and_keeps_no_pending_record() {
    let r = Repo::new();
    write(&r.root, "src/a.txt", "a\n");
    git(&r.root, &["add", "src"]);
    let text = manifest(&r, true).replace("delivery = [\"host\", \"deliver\"]\n", "");
    project_file(&r, &text);
    let before = head(&r.root, "main");
    let (said, result) = round(&r, None);
    let line = result.unwrap();
    assert!(
        line.starts_with(&format!(
            "Regenerate the bundle for main at {}: landed on main at ",
            &before[..7]
        )),
        "{line}\n{said}"
    );
    assert_eq!(head(&r.root, "main^"), before);
    assert!(pending(&r).is_none());
    assert!(
        r.board.store.tasks(None).unwrap().is_empty(),
        "no task filed"
    );
}

#[test]
fn an_input_landing_between_the_publication_and_the_request_asks_for_no_merge() {
    let (r, bare) = generating(true);
    let (made_as, orch) = assessed(&r);
    // Fresh when it is first judged; a source lands while it is published.
    let host = Host::new(&r, &bare).before("publish", || {
        on_main(&r, "src/b.txt", "b\n");
    });
    let refused = landed(&r, &made_as.slug, &orch, &host).1.unwrap_err();
    assert!(
        refused.contains("is stale: it was made of main at"),
        "{refused}"
    );
    assert_eq!(host.verbs(), ["publish"], "no merge asked");
    assert!(Receipt::read(&lands(&r), &made_as.slug).is_none());
}

#[test]
fn the_land_waits_for_a_regenerator_that_runs_when_it_must_read_a_key() {
    let (r, bare) = generating(true);
    let (made_as, orch) = assessed(&r);
    on_main(&r, "sim/other.gd", "extends Node\n");
    let lock = symphony_board::sys::FileLock::attempt(
        fs::File::open(lands(&r).join("regenerate.lock")).unwrap(),
    )
    .unwrap();
    let host = Host::new(&r, &bare);
    let refused = landed(&r, &made_as.slug, &orch, &host).1.unwrap_err();
    assert!(
        refused.starts_with("the regenerator runs, and judges what")
            && refused.contains("nothing published"),
        "{refused}"
    );
    assert!(host.verbs().is_empty());
    drop(lock);
    landed(&r, &made_as.slug, &orch, &host).1.unwrap();
}

#[test]
fn a_record_whose_branch_moved_or_whose_generators_changed_is_not_gone_on_from() {
    let (r, _bare) = generating(true);
    round(&r, None).1.unwrap();
    let made_as = pending(&r).unwrap();
    // Its branch moved by somebody: the round stops and says so, making nothing.
    let branch = format!("refs/heads/{}", made_as.slug);
    git(&r.root, &["update-ref", &branch, &made_as.tip]);
    let stopped = round(&r, None).1.unwrap_err();
    assert!(
        stopped.ends_with(&format!(
            "the branch {} is at {}, not the commit the regenerator made ({}): move it away, and \
             the next round files it",
            made_as.slug,
            &made_as.tip[..7],
            &made_as.head[..7]
        )),
        "{stopped}"
    );
    assert_eq!(made(&r), 1);
    git(&r.root, &["update-ref", &branch, &made_as.head]);
    // A generator the project no longer has made it: cancelled, and the tip made by today's.
    let mut renamed = made_as.clone();
    renamed.made[0].generator = "another".into();
    renamed.write(&lands(&r)).unwrap();
    // Made within the second git dated the first to, of the same tip, tree and message, it would
    // be that very commit, named as the task cancelled: made past it, as a later round is.
    dating_past(&r, &made_as.head);
    let (said, result) = round(&r, None);
    // The same tip, another commit made of it: a name of its own, the cancelled task's left.
    let again = pending(&r).unwrap();
    assert!(result.unwrap().contains(&again.slug), "{said}");
    assert_ne!(again.slug, made_as.slug);
    assert!(
        again
            .slug
            .starts_with(&format!("generated/outputs-at-{}-", &made_as.tip[..12]))
    );
    assert_eq!(
        (made(&r), status(&r, &made_as.slug).as_str()),
        (2, "cancelled")
    );
}

/// A task bound to a pull request whose merge the host refused, then cancelled as stale by a
/// round the host gave no answer to: the repository, the host's bare, and the task.
fn withdrawn_untold() -> (Repo, PathBuf, Pending) {
    let (r, bare) = generating(true);
    let (first, orch) = assessed(&r);
    {
        let host = Host::new(&r, &bare).merging(Merges::Refuses("checks"));
        landed(&r, &first.slug, &orch, &host).1.unwrap_err();
        on_main(&r, "src/b.txt", "b\n");
        let deaf = Host::new(&r, &bare).losing(&["result"]);
        round(&r, Some(&deaf)).1.unwrap();
    }
    assert!(lands(&r).join(WITHDRAWN).exists());
    (r, bare, first)
}

#[test]
fn a_cancelled_tasks_pull_request_is_forgotten_only_once_it_is_told_or_no_longer_open() {
    // Closed on the host: nothing is left to tell.
    let (r, bare, _) = withdrawn_untold();
    let host = Host::new(&r, &bare);
    host.pull.borrow_mut().2 = true;
    round(&r, Some(&host)).1.unwrap();
    assert_eq!(host.verbs(), ["result"]);
    assert!(!lands(&r).join(WITHDRAWN).exists());
    // Merged all the same, by a person: nothing is left to tell, and nothing is published to it.
    let (r, bare, first) = withdrawn_untold();
    let host = Host::new(&r, &bare);
    *host.pull.borrow_mut() = (Some(first.head.clone()), Some(first.head.clone()), false);
    round(&r, Some(&host)).1.unwrap();
    assert_eq!(host.verbs(), ["result"]);
    assert!(!lands(&r).join(WITHDRAWN).exists());
    assert_eq!(status(&r, &first.slug), "cancelled");
    // The host takes no publication, or answers what is no state: still to tell, and said.
    for answer in [
        (
            "publish",
            json!({"state": "unavailable", "why": "no token"}),
        ),
        ("result", json!({"state": "unavailable", "why": "no token"})),
    ] {
        let (r, bare, first) = withdrawn_untold();
        let host = Host::new(&r, &bare).saying(answer.0, answer.1);
        let (said, result) = round(&r, Some(&host));
        result.unwrap();
        assert!(
            said.contains(&format!(
                "the pull request of {}, which was cancelled, was not told",
                first.slug
            )),
            "{said}"
        );
        assert!(lands(&r).join(WITHDRAWN).exists());
        assert!(!host.verbs().contains(&"merge".to_string()));
    }
}

#[test]
fn a_project_file_the_remote_default_does_not_commit_refuses_a_generated_one_too() {
    let (r, bare) = generating(true);
    let (made_as, orch) = assessed(&r);
    // Committed here and pushed nowhere: the generators and keys read here are not the remote's.
    project_file(&r, &format!("{}push = false\n", manifest(&r, true)));
    let host = Host::new(&r, &bare);
    let refused = landed(&r, &made_as.slug, &orch, &host).1.unwrap_err();
    assert!(
        refused.starts_with("symphony.toml here is not the one origin/main commits at"),
        "{refused}"
    );
    assert!(host.verbs().is_empty(), "nothing published");
    assert!(Journal::read(&lands(&r), &made_as.slug).is_none());
}

#[test]
fn a_record_gone_between_the_publication_and_the_request_asks_for_no_merge() {
    let (r, bare) = generating(true);
    let (made_as, orch) = assessed(&r);
    // What a round that found it stale does to the record, while it is published.
    let host = Host::new(&r, &bare).before("publish", || {
        fs::remove_file(lands(&r).join(PENDING)).unwrap();
    });
    let refused = landed(&r, &made_as.slug, &orch, &host).1.unwrap_err();
    assert!(
        refused.contains(&format!(
            "{} is no longer what the regenerator delivers: no merge asked",
            made_as.slug
        )),
        "{refused}"
    );
    assert_eq!(host.verbs(), ["publish"], "no merge asked");
    assert!(Receipt::read(&lands(&r), &made_as.slug).is_none());
}

#[test]
fn a_stale_record_the_board_never_took_goes_with_its_branch() {
    // Its branch made, no task, and an input landed since.
    let (r, _bare, kept) = cut_after_the_record();
    let branch = format!("refs/heads/{}", kept.slug);
    git(&r.root, &["update-ref", &branch, &kept.head]);
    on_main(&r, "src/b.txt", "b\n");
    let (said, result) = round(&r, None);
    let again = pending(&r).unwrap();
    assert!(result.unwrap().contains(&again.slug), "{said}");
    assert_ne!(again.slug, kept.slug);
    assert_eq!(git(&r.root, &["for-each-ref", &branch]), "", "{said}");
    assert!(
        r.board.store.get(&kept.slug).is_err(),
        "nothing filed for it"
    );
    // A branch somebody moved is theirs: it stays.
    let (r, _bare, kept) = cut_after_the_record();
    let branch = format!("refs/heads/{}", kept.slug);
    git(&r.root, &["update-ref", &branch, &kept.tip]);
    on_main(&r, "src/b.txt", "b\n");
    round(&r, None).1.unwrap();
    assert_eq!(head(&r.root, &branch), kept.tip);
}

#[test]
fn a_withdrawal_named_before_its_task_was_cancelled_says_why_it_is_not_told_yet() {
    let (r, bare) = generating(true);
    let (first, orch) = assessed(&r);
    let host = Host::new(&r, &bare).merging(Merges::Refuses("checks"));
    landed(&r, &first.slug, &orch, &host).1.unwrap_err();
    // A round cut after it named the task, before it cancelled it; an input landed since.
    fs::write(lands(&r).join(WITHDRAWN), &first.slug).unwrap();
    on_main(&r, "src/b.txt", "b\n");
    let host = Host::new(&r, &bare);
    let (said, result) = round(&r, Some(&host));
    result.unwrap();
    assert!(
        said.contains(&format!(
            "was not told its evidence no longer stands ({} is review and its evidence stands at \
             {}): its checks may still pass",
            first.slug,
            &first.head[..7]
        )),
        "{said}"
    );
    // The round cancels it, then tells it.
    assert_eq!(status(&r, &first.slug), "cancelled");
    assert_eq!(host.verbs(), ["result", "result", "publish"]);
    assert_eq!(host.request("publish")["snapshot"]["eligible"], false);
    assert!(!lands(&r).join(WITHDRAWN).exists());
}

#[test]
fn a_check_that_passed_on_a_tip_is_not_run_again_while_its_generated_task_waits() {
    let (r, _bare) = generating(true);
    let checks = r.dir.join("checks");
    let check = format!(
        "[verdicts]\ncheck = [\"sh\", \"-c\", \"echo checked >> '{}'\"]\n\n",
        checks.display()
    );
    project_file(&r, &format!("{check}{}", manifest(&r, true)));
    let ran = || {
        fs::read_to_string(&checks)
            .unwrap_or_default()
            .lines()
            .count()
    };
    let tip = head(&r.root, "main");
    round(&r, None).1.unwrap();
    assert_eq!(ran(), 1);
    // Started again while its task waits: the same tip, the pass kept.
    let (said, result) = round(&r, None);
    assert!(result.unwrap().contains("awaiting delivery"), "{said}");
    assert_eq!(ran(), 1, "{said}");
    assert!(
        said.contains(&format!("on main at {} before: not run again", &tip[..7])),
        "{said}"
    );
    // A tip that changed what is made is made and checked.
    on_main(&r, "src/b.txt", "b\n");
    round(&r, None).1.unwrap();
    assert_eq!(ran(), 2);
}

// -- dispatched as it is filed ---------------------------------------------------------------------

/// A round as the board runs one, `vars` in its environment: what it said, and how it ended.
fn round_with(r: &Repo, vars: &[(&str, &str)]) -> (String, Result<String, String>) {
    let mut out = Vec::new();
    let result = regenerate::run_by(&r.board.store, &regenerating(r, vars), &mut out, None);
    (String::from_utf8(out).unwrap(), result)
}

/// The dispatch a write started, as the stand-in recorded it (`land SLUG --dispatch --as ACTOR|…`),
/// run here in its place with `host` answering: who it acted as, and how it ended.
fn replayed(r: &Repo, start: &str, host: &Host) -> (String, Result<String, String>) {
    let words: Vec<&str> = start.split('|').next().unwrap().split(' ').collect();
    let &["land", slug, "--dispatch", "--as", actor] = &words[..] else {
        panic!("not a dispatch: {start}");
    };
    let mut out = Vec::new();
    let ended = symphony_board::land::dispatch_by(
        &r.board.store,
        &landing(r, &[]),
        slug,
        actor,
        &mut out,
        host,
    );
    (actor.to_string(), ended.map_err(refusal))
}

/// A repository delivering by pull request whose bundle is behind its source, with a stand-in for
/// the `tasks` a write starts detached, and an orchestrator the board gives the regenerator's task
/// as it is filed (live past its first live line, and orchestrating another task): the repository,
/// its host, the environment that starts a dispatch, where the stand-in records each start, and
/// the orchestrator.
fn dispatching() -> (Repo, PathBuf, Vec<(String, String)>, PathBuf, String) {
    let (r, bare) = generating(true);
    let (program, record) = stand_in(&r);
    let on = vec![
        ("TASKS_DISPATCH".to_string(), "on".to_string()),
        (
            "TASKS_BIN".to_string(),
            program.to_string_lossy().into_owned(),
        ),
    ];
    let orch = r.board.session("orchestrator");
    r.task("sim/other");
    (r.board.store)
        .take_role("sim/other", &orch, "orchestrator")
        .unwrap();
    r.board.advance(symphony_board::health::LIVE_SECONDS + 1.0);
    r.board.store.touch(&orch).unwrap();
    (r, bare, on, record, orch)
}

fn vars(on: &[(String, String)]) -> Vec<(&str, &str)> {
    on.iter().map(|(n, v)| (n.as_str(), v.as_str())).collect()
}

#[test]
fn a_task_it_files_is_merged_by_its_first_dispatch_on_its_tests_with_nobody_staffed() {
    let (r, bare, on, record, _) = dispatching();
    let on = vars(&on);
    let (said, result) = round_with(&r, &on);
    result.unwrap_or_else(|why| panic!("{why}\n{said}"));
    let made_as = pending(&r).unwrap();
    let slug = made_as.slug.as_str();
    // The dispatch its move to review started, run: published eligible on the test its generator
    // recorded at the head, and merged, with no assessor, no reviewer and no land.
    let host = Host::new(&r, &bare);
    let (_, ended) = replayed(&r, &started(&record, 1)[0], &host);
    let line = ended.unwrap();
    let squash = head(&bare, "main");
    assert!(
        line.starts_with(&format!("landed {slug} on main at {}", &squash[..12])),
        "{line}"
    );
    let published = host.request("publish");
    assert_eq!(
        (
            published["head"].as_str(),
            &published["snapshot"]["eligible"]
        ),
        (Some(made_as.head.as_str()), &json!(true))
    );
    let thread = r.board.store.thread(slug).unwrap();
    assert!(
        !(thread.iter()).any(|m| m.kind == "verdict" && m.text.contains("approve")),
        "{thread:?}"
    );
    assert_eq!(git(&r.root, &["show", "main:gen/out.txt"]), "a");
    assert_eq!(status(&r, slug), "done");
}

#[test]
fn a_task_it_files_is_dispatched_as_one_moved_to_review_and_merged_once_approved_with_no_land() {
    let (r, bare, on, record, orch) = dispatching();
    let on = vars(&on);
    let (said, result) = round_with(&r, &on);
    result.unwrap_or_else(|why| panic!("{why}\n{said}"));
    let made_as = pending(&r).unwrap();
    let slug = made_as.slug.as_str();
    let task = r.board.store.get(slug).unwrap();
    assert_eq!(task.status, "review");
    assert_eq!(task.holders("orchestrator"), [orch.as_str()]);
    // Started as a move to review starts one, with the land's mark, once the round let go of its
    // lock: as its orchestrator, as the session that filed it has left.
    let starts = started(&record, 1);
    assert_eq!(
        starts,
        [format!("land {slug} --dispatch --as {orch}|dispatch|unset")]
    );
    assert!(
        said.contains(&format!(
            "regenerate: {slug}: its dispatch to the host started detached (its lines go to"
        )),
        "{said}"
    );
    // Its mark names who moved it, so a write dispatches it before a pull request binds.
    let mark = lands(&r).join(format!(
        "{}.dispatching",
        symphony_board::land::file_stem(slug)
    ));
    assert_eq!(fs::read_to_string(&mark).unwrap(), task.created_by);
    // A later round finds it dispatched: it starts nothing again.
    let (said, result) = round_with(&r, &on);
    assert!(result.unwrap().contains("awaiting delivery"), "{said}");
    assert!(!said.contains("its dispatch"), "{said}");
    // That dispatch, run with its test gone: its pull request opened assessed by the regenerator,
    // eligible pending on its tests, and the host's merge armed.
    unrecorded(&r);
    let host = Host::new(&r, &bare);
    let (actor, ended) = replayed(&r, &starts[0], &host);
    assert_eq!(actor, orch);
    let line = ended.unwrap();
    assert!(line.contains("dispatched"), "{line}");
    assert_eq!(host.verbs(), ["publish", "arm"]);
    let published = host.request("publish");
    assert_eq!(
        (published["head"].as_str(), &published["operation"]),
        (Some(made_as.head.as_str()), &json!("generated"))
    );
    assert_eq!(published["snapshot"]["eligible"], false);
    assert!(host.is_armed());
    assert!(
        !mark.exists(),
        "bound, its binding dispatches it from now on"
    );
    // Its assessor's needs dispatch it again, by its binding: still pending on its review.
    let assessor = r.board.session("reviewer");
    let needs = [
        "needs",
        slug,
        "review",
        "--tip",
        &made_as.head,
        "--why",
        "the outputs alone",
    ];
    let (code, out, err) = tasks(&r, &assessor, &needs, &on);
    assert_eq!(code, 0, "{out}{err}");
    let starts = started(&record, 2);
    let (actor, ended) = replayed(&r, &starts[1], &host);
    assert_eq!(actor, assessor);
    ended.unwrap();
    assert_eq!(host.request("publish")["snapshot"]["eligible"], false);
    // A fresh reviewer's approve naming its head: published eligible, which the host merges by.
    let reviewer = r.board.session("reviewer");
    r.board
        .store
        .take_role(slug, &reviewer, "reviewer")
        .unwrap();
    let approve = format!("{}: the outputs alone", made_as.head);
    let (code, out, err) = tasks(&r, &reviewer, &["verdict", slug, "approve", &approve], &on);
    assert_eq!(code, 0, "{out}{err}");
    let starts = started(&record, 3);
    let (actor, ended) = replayed(&r, &starts[2], &host);
    assert_eq!(actor, reviewer);
    ended.unwrap();
    assert_eq!(host.request("publish")["snapshot"]["eligible"], true);
    // Nobody ran a land: no merge was asked, the host's own armed merge is what lands it, and the
    // watcher's round closes the task.
    assert!(
        !host.verbs().iter().any(|verb| verb == "merge"),
        "{:?}",
        host.verbs()
    );
    let watching = symphony_board::land::dispatch::Watching {
        transport: Some(&host),
        clock: &symphony_board::land::dispatch::seconds,
        rest: &|_| {},
        rounds: Some(1),
    };
    let mut out = Vec::new();
    symphony_board::land::dispatch::watch(&r.board.store, &landing(&r, &[]), &mut out, &watching)
        .unwrap();
    assert_eq!(
        status(&r, slug),
        "done",
        "{}",
        String::from_utf8_lossy(&out)
    );
    assert_eq!(
        Receipt::read(&lands(&r), slug).unwrap().operation,
        "generated"
    );
    assert_eq!(git(&bare, &["show", "main:gen/out.txt"]), "a");
}

#[test]
fn a_dispatch_of_a_task_it_files_that_does_not_start_is_said_on_its_thread_and_made_by_the_next_write()
 {
    let (r, _bare, on, record, orch) = dispatching();
    // No `tasks` to start: said to its orchestrator as the board's own line, as the session that
    // filed it has left, and its mark left.
    let missing = r.dir.join("no-such-tasks").to_string_lossy().into_owned();
    let (said, result) = round_with(&r, &[("TASKS_DISPATCH", "on"), ("TASKS_BIN", &missing)]);
    result.unwrap_or_else(|why| panic!("{why}\n{said}"));
    let made_as = pending(&r).unwrap();
    let slug = made_as.slug.as_str();
    let thread = r.board.store.thread(slug).unwrap();
    let not = format!("land {slug}: its dispatch to the host did not start: {missing}: ");
    let post = (thread.into_iter())
        .find(|post| post.text.starts_with(&not))
        .unwrap_or_else(|| panic!("{:?}", r.board.said(slug)));
    assert!(
        post.text.ends_with(&format!(
            "; `just land {slug} --dispatch` dispatches it, as a later write to it does"
        )),
        "{}",
        post.text
    );
    assert_eq!(
        (post.sender.as_str(), post.recipient.as_deref()),
        ("board", Some("@orchestrator"))
    );
    let heard = r.board.store.inbox(&orch).unwrap();
    assert!(heard.iter().any(|line| line.id == post.id), "{heard:?}");
    assert!(
        said.contains(&format!(
            "regenerate: {slug}: its dispatch to the host did not start"
        )),
        "{said}"
    );
    // The next write to it dispatches it by its mark: its assessor's needs.
    let assessor = r.board.session("reviewer");
    let needs = [
        "needs",
        slug,
        "review",
        "--tip",
        &made_as.head,
        "--why",
        "w",
    ];
    let (code, out, err) = tasks(&r, &assessor, &needs, &vars(&on));
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(
        started(&record, 1),
        [format!(
            "land {slug} --dispatch --as {assessor}|dispatch|unset"
        )]
    );
}

#[test]
fn a_dispatch_of_a_task_it_files_that_stops_is_said_to_its_orchestrator_who_hears_it() {
    let (r, bare, on, record, orch) = dispatching();
    round_with(&r, &vars(&on)).1.unwrap();
    let slug = pending(&r).unwrap().slug;
    let starts = started(&record, 1);
    // An input changed on the host's main before it ran: what it delivers is stale, refused before
    // anything is published, and said on its thread to its orchestrator, as whom it acts.
    on_main(&r, "src/b.txt", "b\n");
    let host = Host::new(&r, &bare);
    let (actor, ended) = replayed(&r, &starts[0], &host);
    assert_eq!(actor, orch);
    let why = ended.unwrap_err();
    assert!(why.contains("is stale"), "{why}");
    assert!(
        host.verbs().iter().all(|verb| verb != "publish"),
        "{:?}",
        host.verbs()
    );
    let post = r.board.store.thread(&slug).unwrap().pop().unwrap();
    assert!(post.text.contains(&why), "{}", post.text);
    // As the board's own line, authorized as the orchestrator: one of its own would reach no inbox
    // of its.
    assert_eq!(
        (post.sender.as_str(), post.recipient.as_deref()),
        ("board", Some("@orchestrator"))
    );
    let heard = r.board.store.inbox(&orch).unwrap();
    assert!(
        heard.iter().any(|line| line.id == post.id),
        "{:?}",
        heard.iter().map(|line| &line.text).collect::<Vec<_>>()
    );
}

#[test]
fn a_task_a_round_cut_short_left_claimed_is_dispatched_once_the_next_moves_it_to_review() {
    use symphony_board::NewTask;
    let (r, _bare, kept) = cut_after_the_record();
    let (program, record) = stand_in(&r);
    let bin = program.to_string_lossy().into_owned();
    let store = &r.board.store;
    let filer = r.board.session("filer");
    store
        .create(&NewTask::new(&kept.slug, "Regenerate", &filer))
        .unwrap();
    store.claim(&kept.slug, &filer).unwrap();
    let branch = format!("refs/heads/{}", kept.slug);
    git(&r.root, &["update-ref", &branch, &kept.head]);
    let (said, result) = round_with(&r, &[("TASKS_DISPATCH", "on"), ("TASKS_BIN", &bin)]);
    assert!(result.unwrap().contains("awaiting delivery"), "{said}");
    assert_eq!(status(&r, &kept.slug), "review");
    // No orchestrator holds it: its dispatch acts as the session that moved it.
    assert_eq!(
        started(&record, 1),
        [format!(
            "land {} --dispatch --as {filer}|dispatch|unset",
            kept.slug
        )]
    );
}

#[test]
fn a_later_round_dispatches_no_task_bound_to_its_pull_request_or_cancelled() {
    let (r, bare, on, record, orch) = dispatching();
    let on = vars(&on);
    round_with(&r, &on).1.unwrap();
    let slug = pending(&r).unwrap().slug;
    // Its test gone, its dispatch binds it and merges nothing.
    unrecorded(&r);
    let host = Host::new(&r, &bare);
    replayed(&r, &started(&record, 1)[0], &host).1.unwrap();
    // Bound: its writes dispatch it by its binding, and a round starts nothing.
    let (said, result) = round_with(&r, &on);
    assert!(result.unwrap().contains("awaiting delivery"), "{said}");
    assert!(!said.contains("its dispatch"), "{said}");
    // Cancelled, by somebody: its inputs stay, a round waits and starts nothing.
    r.board.store.move_to(&slug, "cancelled", &orch).unwrap();
    let (said, result) = round_with(&r, &on);
    assert!(result.unwrap().contains("was cancelled"), "{said}");
    assert!(!said.contains("its dispatch"), "{said}");
    assert_eq!(fs::read_to_string(&record).unwrap().lines().count(), 1);
}
