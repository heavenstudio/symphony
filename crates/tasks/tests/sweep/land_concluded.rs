//! A top-level task that concluded with a result and no diff, closed as concluded by the post that
//! holds its result (`just tasks done SLUG NOTE --result POST`, `covering::conclude`) in a scratch
//! repository: from a checkout, with no work of its own main lacks where the board records its
//! executors working (read as for a covered close, whose tests try each place), never on a subtask,
//! and never as an approve the land goes by.

use super::covered::{run, works_in};
use super::*;
use symphony_board::covering::conclude;

/// The task that concluded: a measurement, say.
const TRIAL: &str = "tools/trial";

/// `TRIAL` filed, orchestrated by `orch` and claimed by `exe`, with `exe`'s result posted on its
/// thread: the people and the post's number.
fn measured(r: &Repo) -> (People, i64) {
    manifest(r, "");
    let store = &r.board.store;
    let people = People {
        orch: r.board.session("orchestrator"),
        exe: r.board.session("worker"),
        rev: r.board.session("reviewer"),
    };
    r.task(TRIAL);
    store
        .take_role(TRIAL, &people.orch, "orchestrator")
        .unwrap();
    store.claim(TRIAL, &people.exe).unwrap();
    let post = store
        .say(TRIAL, &people.exe, "measured: not adopted", None)
        .unwrap();
    (people, post.id)
}

/// `TRIAL` closed by `exe` from the main checkout, as concluded by `post`.
fn concluding(r: &Repo, exe: &str, post: i64) -> Result<String, symphony_board::Error> {
    let env = r.env(&r.root);
    conclude(&r.board.store, Some(&env), TRIAL, post, exe, "not adopted").map(|t| t.status)
}

#[test]
fn its_executor_closes_it_from_the_command_line_naming_its_post() {
    let r = Repo::new();
    let (people, post) = measured(&r);
    let main = head(&r.root, "main");
    let named = format!("#{post}");
    let (code, out, err) = run(
        &r,
        &[
            "done",
            TRIAL,
            "cargo-gc not adopted",
            "--result",
            &named,
            "--as",
            &people.exe,
        ],
    );
    assert_eq!((code, out.as_str()), (0, "tools/trial is done\n"), "{err}");
    let thread = r.board.store.thread(TRIAL).unwrap();
    let line = thread.last().unwrap();
    assert_eq!(
        (line.kind.as_str(), line.sender.as_str(), line.text.clone()),
        (
            "verdict",
            people.exe.as_str(),
            format!(
                "concluded by #{post}, which holds its result; closed by {}: cargo-gc not adopted",
                people.exe
            )
        )
    );
    // No landing goes by it, and main stays where it is.
    let (_, result) = landed(&r, TRIAL, &people.orch);
    assert_eq!(
        result,
        Err(format!(
            "{TRIAL} is done with no approving verdict from a reviewer"
        ))
    );
    assert_eq!(head(&r.root, "main"), main);
    // Nor does it go back to review.
    let (code, _, err) = run(&r, &["move", TRIAL, "review", "--as", &people.exe]);
    assert_eq!(code, 1);
    assert!(
        err.contains("only an approved task no landing has closed goes back to review"),
        "{err}"
    );
}

#[test]
fn a_branch_of_its_own_ahead_of_main_refuses_naming_its_commits() {
    let r = Repo::new();
    let (people, post) = measured(&r);
    let wt = branch(&r, TRIAL, "tools/gc.sh", "cargo gc\n");
    let short = git(&wt, &["rev-parse", "--short", "HEAD"]);
    assert_eq!(
        concluding(&r, &people.exe, post),
        Err(symphony_board::Error::Refused(format!(
            "{TRIAL} has a branch of its own, {TRIAL}, with 1 commit main does not hold ({short} \
             work on {TRIAL}): that work needs its own review and land, not a close as concluded"
        )))
    );
    assert_eq!(r.board.store.get(TRIAL).unwrap().status, "in_progress");
    // A branch main holds whole is no work of its own.
    git(&r.root, &["merge", "-q", "--ff-only", TRIAL]);
    assert_eq!(concluding(&r, &people.exe, post), Ok("done".into()));
}

/// An approved task that concluded with no land of its own closes where it stands, from the command
/// line; a commit of its own main lacks still refuses.
#[test]
fn an_approved_task_with_no_land_of_its_own_closes_as_concluded() {
    let r = Repo::new();
    manifest(&r, "");
    let people = approved(&r, TRIAL, "the release is out");
    let post = (r.board.store)
        .say(TRIAL, &people.orch, "released", None)
        .unwrap();
    let number = post.id.to_string();
    let closing = [
        "done",
        TRIAL,
        "released",
        "--result",
        &number,
        "--as",
        &people.orch,
    ];
    branch(&r, TRIAL, "tools/gc.sh", "cargo gc\n");
    let (code, _, err) = run(&r, &closing);
    assert_eq!(code, 1);
    assert!(err.contains("not a close as concluded"), "{err}");
    git(&r.root, &["merge", "-q", "--ff-only", TRIAL]);
    let (code, _, err) = run(&r, &closing);
    assert_eq!(code, 0, "{err}");
    let task = r.board.store.get(TRIAL).unwrap();
    assert_eq!(symphony_board::orchestration::unlanded(&task), None);
}

/// The places a covered close reads are read the same way: changes no commit has where its
/// executor works refuse, named as a concluded close's.
#[test]
fn changes_no_commit_has_where_its_executor_works_refuse_naming_them() {
    let r = Repo::new();
    let (people, post) = measured(&r);
    let wt = r.add("agent-trial", Some("worktree-agent-trial"), "main");
    write(&wt, "gc.log", "freed 13.4 GB\n");
    works_in(&r, &people.exe, &wt, "worktree-agent-trial");
    assert_eq!(
        concluding(&r, &people.exe, post),
        Err(symphony_board::Error::Refused(format!(
            "{TRIAL}'s executor {} works in {}, which holds changes no commit has (1 path: \
             gc.log): commit them for their own review and land, or drop them, before a close \
             as concluded",
            people.exe,
            wt.display()
        )))
    );
    fs::remove_file(wt.join("gc.log")).unwrap();
    assert_eq!(concluding(&r, &people.exe, post), Ok("done".into()));
}

#[test]
fn outside_a_checkout_of_its_repository_it_is_refused_but_a_subtask_before_it() {
    let r = Repo::new();
    let (people, post) = measured(&r);
    let outside = r.env(&r.dir);
    for env in [None, Some(&outside)] {
        assert_eq!(
            conclude(&r.board.store, env, TRIAL, post, &people.exe, "x").map(|t| t.status),
            Err(symphony_board::Error::Refused(format!(
                "{TRIAL} is closed as concluded only from a checkout of its repository, which \
                 says what {TRIAL}'s own branch holds"
            )))
        );
    }
    // A subtask is told its own close wherever it asks, before anything of the repository.
    let store = &r.board.store;
    let slice = "tools/trial/slice";
    store
        .create(&symphony_board::NewTask {
            parent: Some(TRIAL.into()),
            ..symphony_board::NewTask::new(slice, "A slice", &people.orch)
        })
        .unwrap();
    for env in [None, Some(&outside)] {
        assert_eq!(
            conclude(store, env, slice, post, &people.exe, "x").map(|t| t.status),
            Err(symphony_board::Error::Refused(format!(
                "{slice} is a subtask: its executor closes it into its parent with {} done \
                 {slice} NOTE, not as concluded",
                store.board_command()
            )))
        );
    }
    assert_eq!(store.get(TRIAL).unwrap().status, "in_progress");
}

#[test]
fn the_command_line_takes_one_close_and_a_posts_number() {
    let r = Repo::new();
    let (people, post) = measured(&r);
    let number = post.to_string();
    for (args, refusal) in [
        (
            vec!["--covered-by", "sim/jump", "--result", number.as_str()],
            "--covered-by and --result are two closes: name the one that is so, nothing was \
             written"
                .to_string(),
        ),
        (
            vec!["--result", "first"],
            "\"first\" is no message's number: nothing was written".to_string(),
        ),
    ] {
        let mut all = vec!["done", TRIAL, "not adopted"];
        all.extend(args);
        all.extend(["--as", &people.exe]);
        let (code, out, err) = run(&r, &all);
        assert_eq!((code, out.as_str()), (1, ""), "{all:?}");
        assert!(err.contains(&refusal), "{all:?}: {err}");
    }
    assert_eq!(r.board.store.get(TRIAL).unwrap().status, "in_progress");
    // The number alone, with no `#`, names the post too.
    let (code, out, err) = run(
        &r,
        &["done", TRIAL, "x", "--result", &number, "--as", &people.exe],
    );
    assert_eq!((code, out.as_str()), (0, "tools/trial is done\n"), "{err}");
}
