//! `symphony-build size-budget ROOT --client`: the client's line alone, with no binary read and no
//! release build, as a task that changes what the client is built from reads it by
//! `just client-size`, which builds and publishes the client first (docs/workflow/CHECKS.md, "Size
//! budgets"). It prints the newest build's weight beside the newest build HEAD commits
//! ([`Committed`]: a branch commits no distribution, so that is the default branch's as the branch
//! has it), the kept builds counted as the whole check counts them ([`Distribution::kept`]) beside
//! the line, and the newest build beside a build's share of the line ([`Reading::share`]). A newest
//! build heavier than both its share and the build HEAD commits is red (exit 1), by what it weighs
//! past the heavier of the two: the growth the change made, never a state the builds before it
//! left. Where the build HEAD commits lags the default branch's landings that HEAD holds
//! ([`lagging`]), that growth is theirs and the checkout's together, which the reading cannot tell
//! apart: it names them and judges none of it (exit 0). The kept builds past the line are no red
//! (exit 0): the release run's size check judges them. A distribution it cannot read, one with no
//! build or none committed at HEAD, and a checkout with no merge base with its default branch, is
//! exit 2.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::Path;

use symphony::reload::CLIENT_PACKAGE;
use symphony_board::live::{MAIN, default_branch};

use super::{BUDGET, CLIENT, Distribution, KEPT, Kept, folder, grouped, read_budget, weighing};

/// The argument in RELEASE's place that reads the client's line alone.
pub(super) const FLAG: &str = "--client";

/// The one file outside [`CLIENT_PACKAGE`] that the client's build reads: the notice styles its
/// shell carries. With the package's files but its guides, it is what `tools/client-key.sh` keys,
/// the inputs the regenerator rebuilds the distribution for.
const NOTICES: &str = "apps/symphony-server/src/notices.css";

/// The client's line, the distribution as it stands and the newest build HEAD commits.
pub(super) struct Reading {
    /// The client's line in [`BUDGET`], in bytes.
    line: u64,
    /// The distribution, holding one build at least.
    client: Distribution,
    committed: Committed,
    /// The default branch's landings the build HEAD commits lags ([`lagging`]).
    lag: Lag,
}

/// The default branch's landings that HEAD holds and changed what the client is built from since
/// the distribution HEAD commits last changed: none once the regenerator's build of them is merged.
struct Lag {
    /// The default branch, as the project names it.
    branch: String,
    /// Each landing, `SHORT SUBJECT`, newest first.
    landings: Vec<String>,
}

/// The newest build of the distribution HEAD commits: its shell, which names it, and its weight,
/// the bytes HEAD holds of the files it names, each once.
struct Committed {
    shell: String,
    weight: u64,
}

impl Reading {
    /// The newest kept build's weight.
    fn newest(&self) -> u64 {
        self.client.builds.first().copied().unwrap_or(0)
    }

    /// How many builds the line holds: the folder's bound, or the builds it holds where it names
    /// none.
    fn held(&self) -> usize {
        match self.client.keep {
            0 => self.client.builds.len().max(1),
            keep => keep,
        }
    }

    /// A build's share of the line: the line less the files beside `assets/`, over the builds it
    /// holds ([`Self::held`]). A build heavier than this is past the line once the folder keeps
    /// that many builds as heavy, as it does after the landings that follow it.
    fn share(&self) -> u64 {
        self.line.saturating_sub(self.client.page) / self.held() as u64
    }

    /// What the newest build weighs past the heavier of its share and the build HEAD commits: the
    /// growth that is its red. None where it weighs no more than either, a build past its share
    /// as the one HEAD commits already was among them.
    fn grown_past(&self) -> Option<u64> {
        let most = self.share().max(self.committed.weight);
        self.newest().checked_sub(most).filter(|past| *past > 0)
    }
}

/// The client's line under `root`, its distribution and the newest build HEAD commits.
pub(super) fn read(root: &Path) -> Result<Reading, String> {
    let line = read_budget(root)?.client;
    let client = folder(&root.join(CLIENT)).map_err(|e| format!("{CLIENT}: {e}"))?;
    if client.builds.is_empty() {
        return Err(format!(
            "{CLIENT}: no build kept to weigh; `just client-update` builds the client and \
             publishes it there"
        ));
    }
    let committed = committed(root)?;
    let lag = lagging(root)?;
    Ok(Reading {
        line,
        client,
        committed,
        lag,
    })
}

/// The landings the build HEAD commits lags: the commits from the last one that changed the
/// distribution, as HEAD holds it, to HEAD's merge base with the default branch, that changed
/// [`CLIENT_PACKAGE`] but its guides or [`NOTICES`]. They are the default branch's alone, as the
/// merge base leaves out the branch's own. The regenerator builds the distribution from them
/// after they land ([`symphony_board::land::regenerate`]), so a branch that merged the default
/// branch in between holds their sources and not their build.
fn lagging(root: &Path) -> Result<Lag, String> {
    let at = |why: String| {
        format!("the landings the distribution HEAD commits lags, whose growth it holds: {why}")
    };
    let branch = default_branch(Some(root))
        .map_err(at)?
        .unwrap_or_else(|| MAIN.to_string());
    let generated = git(root, &["log", "-1", "--format=%H", "HEAD", "--", CLIENT]).map_err(at)?;
    let base = git(root, &["merge-base", "HEAD", &branch]).map_err(at)?;
    let since = format!("{}..{}", generated.trim(), base.trim());
    let landings = git(
        root,
        &[
            "log",
            "--format=%h %s",
            &since,
            "--",
            CLIENT_PACKAGE,
            ":(exclude)*.md",
            NOTICES,
        ],
    )
    .map_err(at)?;
    Ok(Lag {
        branch,
        landings: landings.lines().map(str::to_string).collect(),
    })
}

/// The newest build of the distribution HEAD commits under `root`: its [`KEPT`], then the bytes
/// of the files it names under `assets/`, read from HEAD's tree.
fn committed(root: &Path) -> Result<Committed, String> {
    let at =
        |why: String| format!("the distribution HEAD commits, the newest build's measure: {why}");
    let text = git(root, &["show", &format!("HEAD:./{CLIENT}/{KEPT}")]).map_err(at)?;
    let kept: Kept = serde_json::from_str(&text).map_err(|e| at(format!("{KEPT}: {e}")))?;
    let build =
        (kept.builds.into_iter().next()).ok_or_else(|| at(format!("its {KEPT} names no build")))?;
    let assets = format!("{CLIENT}/assets/");
    let listed = git(root, &["ls-tree", "-l", "-z", "HEAD", "--", &assets]).map_err(at)?;
    // `MODE TYPE OBJECT SIZE\tPATH`, each entry ended by a NUL: the bytes of each file of assets/.
    let mut bytes = BTreeMap::new();
    for entry in listed.split('\0').filter(|entry| !entry.is_empty()) {
        let Some((meta, path)) = entry.split_once('\t') else {
            continue;
        };
        let size = meta
            .split_whitespace()
            .nth(3)
            .and_then(|size| size.parse().ok());
        if let (Some(name), Some(size)) = (path.strip_prefix(&assets), size) {
            bytes.insert(name.to_string(), size);
        }
    }
    let mut weight = 0;
    for name in build.files.iter().collect::<BTreeSet<_>>() {
        weight += bytes.get(name).ok_or_else(|| {
            at(format!(
                "the build {} names {name:?}, which is no file of assets/ at HEAD",
                build.shell
            ))
        })?;
    }
    Ok(Committed {
        shell: build.shell,
        weight,
    })
}

/// `git ARGS` in `root`, on its repository alone: what it printed, or what it said when it failed.
fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let done = symphony::children::output(symphony::children::git().args(args).current_dir(root))
        .map_err(|e| format!("cannot run git in {}: {e}", root.display()))?;
    if done.status.success() {
        return Ok(String::from_utf8_lossy(&done.stdout).into_owned());
    }
    let stderr = String::from_utf8_lossy(&done.stderr);
    let said: Vec<&str> = (stderr.lines().map(str::trim))
        .filter(|line| !line.is_empty())
        .collect();
    Err(format!(
        "git {} failed: {}",
        args.join(" "),
        said.join(" / ")
    ))
}

/// The reading's lines on `out`, the newest build's red on `err`: exit 1 where it grew past its
/// share ([`Reading::grown_past`]) and the build HEAD commits lags no landing ([`lagging`]), else
/// 0.
pub(super) fn report(reading: &Reading, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let (newest, committed) = (reading.newest(), &reading.committed);
    let width = "newest client build".len();
    let beside = if reading.client.shell.as_deref() == Some(committed.shell.as_str()) {
        "the newest build HEAD commits: this checkout's client builds as HEAD's does, or was not \
         built (`just client-size` builds it first)"
            .to_string()
    } else {
        format!(
            "{} the newest build HEAD commits ({} bytes)",
            beside(newest, committed.weight),
            grouped(committed.weight)
        )
    };
    let _ = writeln!(
        out,
        "size-budget: {:<width$}  {} bytes, {beside}",
        "newest client build",
        grouped(newest)
    );
    let lag = &reading.lag;
    if !lag.landings.is_empty() {
        let _ = writeln!(
            out,
            "size-budget: {:<width$}  {} of {} that changed what the client is built from since it \
             was generated: {}; what the newest build weighs beside it is their growth and this \
             checkout's together",
            "HEAD's build lags",
            landings(lag.landings.len()),
            lag.branch,
            lag.landings.join(", ")
        );
    }
    let (kept, line) = (reading.client.kept(), reading.line);
    let within = match kept.checked_sub(line) {
        None | Some(0) => format!("{} within it", grouped(line - kept)),
        Some(past) => format!(
            "{} past it, which the release run's size check judges: a change answers for its own \
             build's growth (a build's share)",
            grouped(past)
        ),
    };
    let _ = writeln!(
        out,
        "size-budget: {:<width$}  {} of its line's {} bytes in {BUDGET}, {within} ({}, and {} of \
         page)",
        "embedded client",
        grouped(kept),
        grouped(line),
        weighing(&reading.client.builds),
        grouped(reading.client.page)
    );
    let (share, held) = (reading.share(), reading.held());
    let stands = match reading.grown_past() {
        None => match newest.checked_sub(share) {
            None | Some(0) => format!("the newest build is {} within it", grouped(share - newest)),
            Some(over) => format!(
                "the newest build is {} past it, as the build HEAD commits is ({} past), and no \
                 heavier",
                grouped(over),
                grouped(committed.weight - share)
            ),
        },
        // Their growth and the checkout's are one number here: blaming it on the change would make
        // a task answer for a landing before it.
        Some(past) if !lag.landings.is_empty() => format!(
            "the newest build is {} past the heavier of it and the build HEAD commits, which is \
             not judged here: HEAD's build lags {} of {} (above), whose growth it may be, and the \
             release run's size check judges it",
            grouped(past),
            landings(lag.landings.len()),
            lag.branch
        ),
        Some(past) => return red(reading, past, err),
    };
    let _ = writeln!(
        out,
        "size-budget: {:<width$}  {} bytes, the line less the page over the {held} builds the \
         folder keeps: {stands}",
        "a build's share",
        grouped(share)
    );
    0
}

/// The newest build's red on `err`, `past` what it may weigh ([`Reading::grown_past`]): exit 1.
fn red(reading: &Reading, past: u64, err: &mut dyn Write) -> i32 {
    let (newest, committed) = (reading.newest(), &reading.committed);
    let (share, held, line) = (reading.share(), reading.held(), reading.line);
    let heavier = if committed.weight > share {
        format!(
            ", or the {} of the newest build HEAD commits, which is heavier",
            grouped(committed.weight)
        )
    } else {
        String::new()
    };
    let _ = writeln!(
        err,
        "size-budget: the newest client build is {} bytes, {} past what it may weigh: a build's \
         share of the client's line, {} bytes ({} in {BUDGET} less {} of page, over the {held} \
         builds the folder keeps){heavier}. {held} builds as heavy are past the line, so the \
         release run's size check is red once the folder keeps them. See what grew: the files \
         `jq -r '.builds[0].files[]' {CLIENT}/{KEPT}` names in {CLIENT}/assets, beside those \
         `git show HEAD:./{CLIENT}/{KEPT}` names for its `.builds[0]`. A reduction takes the \
         bytes back first; the client's line is raised only as a binary's is \
         (docs/workflow/CHECKS.md, \"A red at the size check\").",
        grouped(newest),
        grouped(past),
        grouped(share),
        grouped(line),
        grouped(reading.client.page)
    );
    1
}

/// `1 landing`, `2 landings`.
fn landings(count: usize) -> String {
    match count {
        1 => "1 landing".to_string(),
        count => format!("{count} landings"),
    }
}

/// How `bytes` stands beside `other`: `7,131 bytes more than`, `less than` or `as heavy as`.
fn beside(bytes: u64, other: u64) -> String {
    match bytes.cmp(&other) {
        std::cmp::Ordering::Greater => format!("{} bytes more than", grouped(bytes - other)),
        std::cmp::Ordering::Less => format!("{} bytes less than", grouped(other - bytes)),
        std::cmp::Ordering::Equal => "as heavy as".to_string(),
    }
}

#[cfg(test)]
mod tests;
