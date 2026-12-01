use super::*;
use crate::test_tree::Tree;
use std::fs;

/// The bytes of each build's shell; its chunk holds the rest of its weight.
const SHELL: usize = 100;
/// The bytes of the distribution's `index.html`.
const INDEX: usize = 30;

/// A checkout whose client line is `room` bytes past its page (`line_of`), and whose distribution
/// holds `builds` committed at HEAD.
fn checkout(builds: &[(&str, usize)], room: u64) -> Tree {
    let tree = Tree::new();
    git(&tree, &["init", "-q", "-b", "main"]);
    publish(&tree, builds);
    tree.write(BUDGET, &budget(line_of(builds, room)));
    git(&tree, &["add", "-A"]);
    git(
        &tree,
        &["commit", "-q", "--no-verify", "-m", "the distribution"],
    );
    tree
}

/// A budget file whose client line is `line`; its binaries' lines the reading does not read.
fn budget(line: u64) -> String {
    format!("client = {line}\n\n[binaries]\nsymphony = 1\n")
}

/// The client line `room` bytes past the page of a distribution of as many builds as `builds`.
fn line_of(builds: &[(&str, usize)], room: u64) -> u64 {
    page(builds) + room
}

/// The bytes beside `assets/` of a distribution of `builds`: `index.html` and its `builds.json`.
fn page(builds: &[(&str, usize)]) -> u64 {
    (INDEX + kept_json(builds).len()) as u64
}

/// `builds.json` as `symphony-build publish-client` writes it for `builds`, newest first.
fn kept_json(builds: &[(&str, usize)]) -> String {
    let builds: Vec<_> = (builds.iter())
        .map(|(name, _)| {
            serde_json::json!({
                "shell": format!("shell-{name}.js"),
                "files": [format!("shell-{name}.js"), format!("chunk-{name}.js")]
            })
        })
        .collect();
    serde_json::to_string_pretty(&serde_json::json!({"keep": 3, "builds": builds})).unwrap() + "\n"
}

/// The distribution under `tree` made to hold `builds` (a name and a weight each, newest first),
/// as `just client-update` leaves it: each a shell and a chunk, the page, and no other file.
fn publish(tree: &Tree, builds: &[(&str, usize)]) {
    let _ = fs::remove_dir_all(tree.path(CLIENT));
    tree.write(&format!("{CLIENT}/index.html"), &"i".repeat(INDEX));
    tree.write(&format!("{CLIENT}/{KEPT}"), &kept_json(builds));
    for (name, weight) in builds {
        tree.write(
            &format!("{CLIENT}/assets/shell-{name}.js"),
            &"s".repeat(SHELL),
        );
        tree.write(
            &format!("{CLIENT}/assets/chunk-{name}.js"),
            &"c".repeat(weight - SHELL),
        );
    }
}

/// `git ARGS` in `tree`, as an author of the test's own.
fn git(tree: &Tree, args: &[&str]) {
    let done = symphony::children::output(
        symphony::children::git()
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(&tree.root),
    )
    .unwrap();
    assert!(done.status.success(), "{done:?}");
}

/// `symphony-build size-budget ROOT --client` on `tree`: its exit code, stdout and stderr.
fn run(tree: &Tree) -> (i32, String, String) {
    let args = [tree.root.to_str().unwrap().to_string(), FLAG.to_string()];
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = super::super::main(&args, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

/// The line of `out` that starts `size-budget: LABEL`.
fn line<'a>(out: &'a str, label: &str) -> &'a str {
    (out.lines())
        .find(|line| line.starts_with(&format!("size-budget: {label} ")))
        .unwrap_or_else(|| panic!("no {label} line: {out}"))
}

/// Three builds of 1,000 bytes, as main commits them.
const MAIN: [(&str, usize); 3] = [("c", 1_000), ("b", 1_000), ("a", 1_000)];

#[test]
fn a_build_within_its_share_prints_it_beside_the_line_with_no_binary_and_exits_zero() {
    // A line with room for three builds of 1,500 beside the page; the branch's build of 1,100 is
    // published over main's, the oldest of them dropped. No release folder: no binary is read.
    let tree = checkout(&MAIN, 4_500);
    let branch = [("d", 1_100), ("c", 1_000), ("b", 1_000)];
    publish(&tree, &branch);
    let (paged, lined) = (page(&branch), line_of(&MAIN, 4_500));
    assert_eq!(paged, page(&MAIN), "the names are as long");
    let kept = 3_100 + paged;
    let (code, out, err) = run(&tree);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert_eq!(
        out,
        format!(
            "size-budget: newest client build  1,100 bytes, 100 bytes more than the newest build \
             HEAD commits (1,000 bytes)\n\
             size-budget: embedded client      {} of its line's {} bytes in \
             tools/size-budget.toml, 1,400 within it (3 builds of 1,100, 1,000 and 1,000 bytes, \
             newest first, and {} of page)\n\
             size-budget: a build's share      1,500 bytes, the line less the page over the 3 \
             builds the folder keeps: the newest build is 400 within it\n",
            grouped(kept),
            grouped(lined),
            grouped(paged)
        )
    );
    assert!(!tree.path("release").exists());
    // A build lighter than HEAD's, or as heavy, says so.
    publish(&tree, &[("d", 900), ("c", 1_000), ("b", 1_000)]);
    let (_, out, _) = run(&tree);
    assert!(
        line(&out, "newest client build").ends_with(
            "900 bytes, 100 bytes less than the newest build HEAD commits (1,000 bytes)"
        ),
        "{out}"
    );
    publish(&tree, &[("d", 1_000), ("c", 1_000), ("b", 1_000)]);
    let (_, out, _) = run(&tree);
    assert!(
        line(&out, "newest client build")
            .ends_with("1,000 bytes, as heavy as the newest build HEAD commits (1,000 bytes)"),
        "{out}"
    );
}

#[test]
fn a_build_grown_past_its_share_is_red_by_what_it_weighs_past_it() {
    // A share of 1,050 a build; main's builds within it, the branch's 30 past it.
    let tree = checkout(&MAIN, 3_150);
    publish(&tree, &[("d", 1_080), ("c", 1_000), ("b", 1_000)]);
    let (lined, paged) = (line_of(&MAIN, 3_150), page(&MAIN));
    let (code, out, err) = run(&tree);
    assert_eq!(code, 1, "{out}{err}");
    // The two lines before it still print; the share's is the red.
    assert!(
        line(&out, "newest client build").contains("1,080 bytes, 80 bytes more than"),
        "{out}"
    );
    assert!(
        line(&out, "embedded client").contains(", 70 within it ("),
        "{out}"
    );
    assert!(!out.contains("a build's share"), "{out}");
    assert_eq!(
        err,
        format!(
            "size-budget: the newest client build is 1,080 bytes, 30 past what it may weigh: a \
             build's share of the client's line, 1,050 bytes ({} in tools/size-budget.toml less {} \
             of page, over the 3 builds the folder keeps). 3 builds as heavy are past the line, \
             so the release run's size check is red once the folder keeps them. See what grew: \
             the files `jq -r '.builds[0].files[]' apps/symphony-server/client/public/builds.json` \
             names in apps/symphony-server/client/public/assets, beside those `git show \
             HEAD:./apps/symphony-server/client/public/builds.json` names for its `.builds[0]`. A \
             reduction takes the bytes back first; the client's line is raised only as a binary's \
             is (docs/workflow/CHECKS.md, \"A red at the size check\").\n",
            grouped(lined),
            grouped(paged)
        )
    );
    // At its share, no red.
    publish(&tree, &[("d", 1_050), ("c", 1_000), ("b", 1_000)]);
    let (code, out, err) = run(&tree);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert!(
        line(&out, "a build's share").ends_with("the newest build is 0 within it"),
        "{out}"
    );
    // Three builds at their share are the line itself, within it.
    let main = [("c", 1_050), ("b", 1_050), ("a", 1_050)];
    let tree = checkout(&main, 3_150);
    publish(&tree, &[("d", 1_050), ("c", 1_050), ("b", 1_050)]);
    let (code, out, err) = run(&tree);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert!(
        line(&out, "embedded client").contains(&format!(
            "{} of its line's {} bytes in tools/size-budget.toml, 0 within it (",
            grouped(lined),
            grouped(lined)
        )),
        "{out}"
    );
}

#[test]
fn a_build_past_its_share_as_heads_already_was_is_red_only_by_what_it_grew() {
    // Main's newest build of 1,100 is 50 past a share of 1,050: a state no branch made.
    let main = [("c", 1_100), ("b", 1_000), ("a", 1_000)];
    let tree = checkout(&main, 3_150);
    // Lighter than HEAD's, or as heavy: past its share and no red.
    for (weight, over) in [(1_090, 40), (1_100, 50)] {
        publish(&tree, &[("d", weight), ("c", 1_100), ("b", 1_000)]);
        let (code, out, err) = run(&tree);
        assert_eq!((code, err.as_str()), (0, ""), "{weight}: {out}");
        assert!(
            line(&out, "a build's share").ends_with(&format!(
                "the newest build is {over} past it, as the build HEAD commits is (50 past), and \
                 no heavier"
            )),
            "{weight}: {out}"
        );
    }
    // Heavier: red by its growth alone, beside HEAD's build, not its share.
    publish(&tree, &[("d", 1_120), ("c", 1_100), ("b", 1_000)]);
    let (code, out, err) = run(&tree);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        err.starts_with(
            "size-budget: the newest client build is 1,120 bytes, 20 past what it may weigh: a \
             build's share of the client's line, 1,050 bytes ("
        ) && err.contains(
            " over the 3 builds the folder keeps), or the 1,100 of the newest build HEAD \
             commits, which is heavier. 3 builds as heavy"
        ),
        "{err}"
    );
    // The folder as HEAD commits it, no build of the branch's own: no growth, said as such.
    publish(&tree, &main);
    let (code, out, err) = run(&tree);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert!(
        line(&out, "newest client build").ends_with(
            "1,100 bytes, the newest build HEAD commits: this checkout's client builds as HEAD's \
             does, or was not built (`just client-size` builds it first)"
        ),
        "{out}"
    );
}

#[test]
fn the_kept_builds_past_the_line_are_no_red_when_the_newest_is_within_its_share() {
    // Main's builds of 1,200 under a share of 1,050: the folder past the line before the branch.
    let main = [("c", 1_200), ("b", 1_200), ("a", 1_200)];
    let tree = checkout(&main, 3_150);
    publish(&tree, &[("d", 1_000), ("c", 1_200), ("b", 1_200)]);
    let (code, out, err) = run(&tree);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert!(
        line(&out, "embedded client").contains(
            " in tools/size-budget.toml, 250 past it, which the release run's size check judges: \
             a change answers for its own build's growth (a build's share) (3 builds of 1,000, \
             1,200 and 1,200 bytes"
        ),
        "{out}"
    );
    assert!(
        line(&out, "a build's share").ends_with("the newest build is 50 within it"),
        "{out}"
    );
}

#[test]
fn the_build_head_commits_is_read_from_head_not_from_the_build_before_the_newest() {
    // Each `just client-update` keeps the branch's build before it: the build before the newest is
    // the branch's own, which would hide a growth past the share or invent one.
    let tree = checkout(&MAIN, 3_150);
    // 1,100 then 1,090: lighter than the branch's first, 40 past a share heavier than main's.
    publish(&tree, &[("e", 1_090), ("d", 1_100), ("c", 1_000)]);
    let (code, out, err) = run(&tree);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        err.contains("1,090 bytes, 40 past what it may weigh"),
        "{err}"
    );
    // A third, and HEAD's newest build is no longer kept: HEAD's tree still weighs it.
    publish(&tree, &[("f", 1_040), ("e", 1_090), ("d", 1_100)]);
    let (code, out, err) = run(&tree);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert!(
        line(&out, "newest client build").ends_with(
            "1,040 bytes, 40 bytes more than the newest build HEAD commits (1,000 bytes)"
        ),
        "{out}"
    );
}

/// `path` under `tree` written with `subject` and committed as `subject`, with what the index holds
/// already: its short hash.
fn land(tree: &Tree, path: &str, subject: &str) -> String {
    tree.write(path, subject);
    git(tree, &["add", "--", path]);
    git(tree, &["commit", "-q", "--no-verify", "-m", subject]);
    let done = symphony::children::output(
        symphony::children::git()
            .args(["log", "-1", "--format=%h"])
            .current_dir(&tree.root),
    )
    .unwrap();
    String::from_utf8(done.stdout).unwrap().trim().to_string()
}

#[test]
fn mains_client_landings_since_its_distribution_are_named_and_a_growth_past_is_not_blamed() {
    // A share of 1,050. The task branches off before main's landings, commits a client change of
    // its own, then merges main before the regenerator's build of them lands.
    let tree = checkout(&MAIN, 3_150);
    git(&tree, &["checkout", "-q", "-b", "task"]);
    land(&tree, "apps/symphony-web/src/own.tsx", "app/task-own");
    git(&tree, &["checkout", "-q", "main"]);
    let page = land(&tree, "apps/symphony-web/src/page.tsx", "app/page");
    land(&tree, "apps/symphony-web/AGENTS.md", "docs/client-guide");
    let notices = land(&tree, "apps/symphony-server/src/notices.css", "app/notices");
    land(&tree, "crates/elsewhere.rs", "tools/elsewhere");
    git(&tree, &["checkout", "-q", "task"]);
    git(&tree, &["merge", "-q", "--no-edit", "main"]);
    // The landings that changed what the client is built from, newest first: neither the guide's,
    // nor one outside the client, nor the task's own.
    let lags = format!(
        "size-budget: HEAD's build lags    2 landings of main that changed what the client is \
         built from since it was generated: {notices} app/notices, {page} app/page; what the \
         newest build weighs beside it is their growth and this checkout's together\n"
    );
    // Within its share: the lag said, no red.
    publish(&tree, &[("d", 1_020), ("c", 1_000), ("b", 1_000)]);
    let (code, out, err) = run(&tree);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert!(out.contains(&lags), "{out}");
    assert!(
        line(&out, "a build's share").ends_with("the newest build is 30 within it"),
        "{out}"
    );
    // 30 past its share: theirs or the task's, not blamed.
    publish(&tree, &[("d", 1_080), ("c", 1_000), ("b", 1_000)]);
    let (code, out, err) = run(&tree);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert!(out.contains(&lags), "{out}");
    assert!(
        line(&out, "a build's share").ends_with(
            "the newest build is 30 past the heavier of it and the build HEAD commits, which is \
             not judged here: HEAD's build lags 2 landings of main (above), whose growth it may \
             be, and the release run's size check judges it"
        ),
        "{out}"
    );
    // The regenerator's build of them lands and the task merges it: nothing lags, and a growth
    // past the heavier of its share and that build is the task's red.
    git(&tree, &["checkout", "-q", "main"]);
    publish(&tree, &[("e", 1_060), ("c", 1_000), ("b", 1_000)]);
    git(&tree, &["add", "-A", "--", CLIENT]);
    land(&tree, "crates/generated.rs", "generated/outputs-at-main");
    git(&tree, &["checkout", "-q", "task"]);
    git(&tree, &["merge", "-q", "--no-edit", "main"]);
    publish(&tree, &[("f", 1_100), ("e", 1_060), ("c", 1_000)]);
    let (code, out, err) = run(&tree);
    assert_eq!(code, 1, "{out}{err}");
    assert!(!out.contains("HEAD's build lags"), "{out}");
    assert!(
        err.starts_with("size-budget: the newest client build is 1,100 bytes, 40 past")
            && err.contains("or the 1,060 of the newest build HEAD commits, which is heavier"),
        "{err}"
    );
    // One landing after it, named alone.
    git(&tree, &["checkout", "-q", "main"]);
    let after = land(&tree, "apps/symphony-web/src/after.tsx", "app/after");
    git(&tree, &["checkout", "-q", "task"]);
    git(&tree, &["merge", "-q", "--no-edit", "main"]);
    let (code, out, err) = run(&tree);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert!(
        line(&out, "HEAD's build lags").contains(&format!(
            "1 landing of main that changed what the client is built from since it was \
             generated: {after} app/after;"
        )),
        "{out}"
    );
}

#[test]
fn the_default_branch_is_the_projects_and_one_with_no_merge_base_is_an_error() {
    let tree = checkout(&MAIN, 4_500);
    git(&tree, &["branch", "-m", "main", "trunk"]);
    let (code, out, err) = run(&tree);
    assert_eq!((code, out.as_str()), (2, ""), "{err}");
    assert!(
        err.starts_with(
            "symphony-build size-budget: the landings the distribution HEAD commits lags, whose \
             growth it holds: git merge-base HEAD main failed: "
        ),
        "{err}"
    );
    // The branch the project file names.
    tree.write("symphony.toml", "[project]\ndefault_branch = \"trunk\"\n");
    let (code, out, err) = run(&tree);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    // A blank one, which the board and the land refuse too.
    tree.write("symphony.toml", "[project]\ndefault_branch = \" \"\n");
    let (code, _, err) = run(&tree);
    assert_eq!(code, 2);
    assert_eq!(
        err,
        "symphony-build size-budget: the landings the distribution HEAD commits lags, whose \
         growth it holds: [project] default_branch is empty\n"
    );
}

#[test]
fn a_share_is_the_line_less_the_page_over_the_builds_the_folder_keeps() {
    let reading = |line: u64, builds: Vec<u64>, keep: usize, page: u64, committed: u64| Reading {
        line,
        client: Distribution {
            embedded: 0,
            files: 0,
            newest: None,
            builds,
            shell: None,
            keep,
            page,
        },
        committed: Committed {
            shell: "shell.js".into(),
            weight: committed,
        },
        lag: Lag {
            branch: "main".into(),
            landings: Vec::new(),
        },
    };
    // Its bound, though it holds fewer; rounded down, so three builds of it are within the line.
    let one = reading(3_010, vec![1_000], 3, 10, 900);
    assert_eq!((one.held(), one.share()), (3, 1_000));
    assert_eq!(one.grown_past(), None);
    let one = reading(3_012, vec![1_001], 3, 10, 900);
    assert_eq!(one.share(), 1_000);
    assert_eq!(one.grown_past(), Some(1));
    // No bound named: the builds it holds.
    let unbound = reading(2_010, vec![1_000, 900], 0, 10, 900);
    assert_eq!((unbound.held(), unbound.share()), (2, 1_000));
    // A page past the line leaves no share: past by all but what HEAD's build already weighed.
    let crowded = reading(5, vec![700], 3, 10, 600);
    assert_eq!(crowded.share(), 0);
    assert_eq!(crowded.grown_past(), Some(100));
    let crowded = reading(5, vec![600], 3, 10, 600);
    assert_eq!(crowded.grown_past(), None);
}

#[test]
fn a_distribution_with_no_build_or_none_committed_at_head_is_an_error_not_a_verdict() {
    let refused = |tree: &Tree| -> String {
        let (code, out, err) = run(tree);
        assert_eq!((code, out.as_str()), (2, ""), "{err}");
        err
    };
    let none = "symphony-build size-budget: apps/symphony-server/client/public: no build kept to \
                weigh; `just client-update` builds the client and publishes it there\n";
    // No distribution, or one whose builds.json names no build.
    let tree = checkout(&MAIN, 4_500);
    fs::remove_dir_all(tree.path(CLIENT)).unwrap();
    assert_eq!(refused(&tree), none);
    publish(&tree, &[]);
    assert_eq!(refused(&tree), none);
    // No repository, or none committing the distribution: nothing to weigh the newest against.
    let tree = Tree::new();
    publish(&tree, &MAIN);
    tree.write(BUDGET, &budget(10_000));
    assert!(refused(&tree).starts_with(
        "symphony-build size-budget: the distribution HEAD commits, the newest build's \
             measure: git show HEAD:./apps/symphony-server/client/public/builds.json failed: "
    ));
    git(&tree, &["init", "-q", "-b", "main"]);
    tree.write("README", "no client");
    git(&tree, &["add", "README"]);
    git(&tree, &["commit", "-q", "--no-verify", "-m", "no client"]);
    assert!(
        refused(&tree).contains(" the newest build's measure: git show HEAD:./"),
        "the distribution not committed"
    );
    // A committed builds.json that names no build, or a file HEAD's tree lacks.
    for (text, said) in [
        (
            "{\"keep\": 3, \"builds\": []}".to_string(),
            "its builds.json names no build".to_string(),
        ),
        (
            kept_json(&[("z", 1_000)]),
            "the build shell-z.js names \"chunk-z.js\", which is no file of assets/ at HEAD"
                .to_string(),
        ),
        ("not json".into(), "builds.json: expected".into()),
    ] {
        let tree = checkout(&MAIN, 4_500);
        tree.write(&format!("{CLIENT}/{KEPT}"), &text);
        tree.write(&format!("{CLIENT}/assets/shell-z.js"), "s");
        git(&tree, &["add", "-A"]);
        git(&tree, &["commit", "-q", "--no-verify", "-m", "odd"]);
        publish(&tree, &MAIN);
        let err = refused(&tree);
        assert!(
            err.starts_with(
                "symphony-build size-budget: the distribution HEAD commits, the newest build's \
                 measure: "
            ) && err.contains(&said),
            "{text}: {err}"
        );
    }
}

#[test]
fn a_budget_or_a_distribution_it_cannot_read_is_an_error_as_in_the_whole_check() {
    let tree = checkout(&MAIN, 4_500);
    tree.write(BUDGET, "client = \"big\"\n[binaries]\n");
    let (code, out, err) = run(&tree);
    assert_eq!((code, out.as_str()), (2, ""));
    assert!(
        err.starts_with("symphony-build size-budget: tools/size-budget.toml: ")
            && err.contains("invalid type"),
        "{err}"
    );
    // A budget file with no binaries' table is no budget file, though the reading reads none.
    tree.write(BUDGET, "client = 10\n");
    let (code, _, err) = run(&tree);
    assert_eq!(code, 2);
    assert!(err.contains("missing field `binaries`"), "{err}");
    tree.write(BUDGET, &budget(10_000));
    tree.write(&format!("{CLIENT}/assets/stale.js"), "s");
    let (code, _, err) = run(&tree);
    assert_eq!(code, 2);
    assert!(
        err.starts_with(
            "symphony-build size-budget: apps/symphony-server/client/public: builds.json names \
             no build that holds assets/stale.js"
        ),
        "{err}"
    );
}

#[test]
fn this_checkouts_committed_distribution_reads_at_head() {
    let ours = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let reading = read(&ours).unwrap();
    assert!(reading.committed.weight > 0);
    assert!(reading.share() > 0);
}

#[test]
fn the_client_size_recipe_builds_the_client_then_reads_it_alone_through_the_recorder() {
    // The client's build first, so a reading never weighs a folder no build of this checkout left;
    // then the reading, with no binary built for release.
    let justfile =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../justfile")).unwrap();
    let recipe: Vec<&str> = (justfile.lines())
        .skip_while(|line| !line.starts_with("client-size:"))
        .take_while(|line| line.starts_with("client-size:") || line.starts_with("    "))
        .collect();
    assert_eq!(
        recipe,
        [
            "client-size: client-update",
            "    @{{record}} --pipeline size build \"just client-size\" tools/rs-bin.sh \
             symphony-build size-budget . --client"
        ]
    );
}
