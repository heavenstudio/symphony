//! A holder's health off the feed (perf/feed-deltas): the server sends it once, as the holder's
//! `session` change, never again in each task it holds, so the task board's wait lines and a task
//! page's role chips take it from that change: every task of that holder, none of another's. The
//! task page says `lost` once the session is gone; the board marks only stale holders. The tasks are
//! the look-parity fixture's, each executed by `example`.
use super::{SHOWN, chrome, chrome::Chrome, look_parity, site::Site, wait_for_feed};
use serde_json::{Value, json};

/// The board fixture at its version, with the look-parity tasks, task page and thread.
fn site() -> Site {
    let site = crate::site();
    let content = look_parity::responses();
    for path in ["/api/task-board", "/api/task-page", "/api/task-history"] {
        site.set_json(path, &content[path]);
    }
    site
}

/// Each role chip the page shows, as its health and its title.
const CHIPS: &str = "[...document.querySelectorAll('main .chip[class*=\"health-\"]')].map(chip => [chip.className.match(/health-([a-z]+)/)[1], chip.title])";

fn chips(page: &mut Chrome) -> Vec<(String, String)> {
    serde_json::from_value(page.eval(CHIPS)).unwrap()
}

/// `handle`'s session, as the feed's `session` change carries it, at `health`.
fn session(handle: &str, health: &str) -> Value {
    json!({"handle":handle,"kind":"worker","parent":null,"worktree":"/fixture","branch":"visual/example",
        "model":"fixture","host":"fixture","affinity":[],"connected":1.0,"last_seen":0.0,
        "last_tool":null,"left_at":null,"health":health})
}

/// Push one `session` change of `handle` at `version`: its record, or its removal.
fn push(site: &Site, version: u64, handle: &str, health: Option<&str>) {
    let data = match health {
        Some(health) => json!({"key":handle,"value":session(handle, health)}),
        None => json!({"key":handle,"removed":true}),
    };
    site.push(
        version,
        &json!({"version":version,"changes":[{"region":"session","data":data}]}).to_string(),
    );
}

/// Wait until every one of the `count` role chips the page shows says `health`.
#[track_caller]
fn every_chip_says(page: &mut Chrome, count: usize, health: &str) {
    let all = format!(
        "(() => {{ const chips = {CHIPS}; return chips.length === {count} && chips.every(([h]) => h === {}); }})()",
        json!(health)
    );
    assert!(
        page.wait_for(&all, SHOWN),
        "not every chip says {health}: {:?}",
        chips(page)
    );
    for (_, title) in chips(page) {
        assert!(title.ends_with(&format!(" is {health}")), "{title}");
    }
}

/// Open `path` once its role chips are drawn and its feed is open: how many it shows.
fn opened(page: &mut Chrome, site: &Site, path: &str) -> usize {
    page.open(&site.url(path));
    assert!(
        page.wait_for(
            "document.querySelectorAll('main .chip.health-live').length > 0",
            SHOWN
        ),
        "no role chip was drawn on {path}: {:?}",
        page.eval("document.querySelector('main')?.innerText")
    );
    wait_for_feed(site).expect("the page never followed the feed");
    chips(page).len()
}

/// The board's cards span stages on a wide screen; on a phone only Review mounts initially.
fn opened_board(page: &mut Chrome, site: &Site) {
    page.viewport(1600, 1000, false);
    page.open(&site.url("/tasks"));
    page.reveal("#column-review");
    assert!(page.wait_for(
        "document.querySelector('.column[data-status=review] .taskcard') !== null",
        SHOWN
    ));
    page.reveal("#column-ready");
    assert!(
        page.wait_for(
            "['visual/ready', 'visual/in-progress', 'visual/review'].every(slug => document.querySelector(`[data-slug=\"${slug}\"] .task-wait`) !== null) && ['ready','in_progress','review'].every(status => document.querySelector(`.column[data-status=${status}]`)?.getAttribute('aria-busy') === 'false')",
            SHOWN
        ),
        "the board did not draw its cards: {:?}",
        page.eval("document.querySelector('main')?.innerText")
    );
    wait_for_feed(site).expect("the page never followed the feed");
}

/// Read the approved board's plain reason, including its holder's stale marker.
fn wait_reason(slug: &str) -> String {
    format!("document.querySelector('[data-slug=\"{slug}\"] .task-wait .why')?.textContent")
}

#[track_caller]
fn wait_reasons(page: &mut Chrome, example: &str, other: &str) {
    let expected = json!([example, example, other]);
    let actual = format!(
        "[{}, {}, {}]",
        wait_reason("visual/ready"),
        wait_reason("visual/in-progress"),
        wait_reason("visual/review")
    );
    assert!(
        page.wait_for(
            &format!("JSON.stringify({actual}) === JSON.stringify({expected})"),
            SHOWN
        ),
        "wait reasons: {:?}, expected {expected}",
        page.eval(&actual)
    );
}

#[test]
fn the_boards_wait_lines_take_their_holders_health_from_its_session() {
    let site = site();
    let mut listing = look_parity::responses()["/api/task-board"].clone();
    for task in listing["tasks"].as_array_mut().unwrap() {
        let handle = match task["slug"].as_str().unwrap() {
            "visual/ready" | "visual/in-progress" => "example",
            "visual/review" => "someone-else",
            _ => continue,
        };
        task["roles"][0]["handle"] = json!(handle);
        task["waits_on"] = json!({"kind":"working","who":handle,"why":"executor","since":1.0});
    }
    site.set_json("/api/task-board", &listing);
    let Some(mut page) = chrome() else { return };
    opened_board(&mut page, &site);
    // Session events can request a listing refresh too. Keep it unanswered so only their
    // deltas can update these reasons, even when a slow browser reaches the refresh's debounce.
    site.hold_route("/api/task-board", true);
    wait_reasons(&mut page, "executor example", "executor someone-else");
    assert_eq!(
        page.eval("document.querySelectorAll('main .chip[class*=\"health-\"]').length"),
        json!(0)
    );

    push(&site, 4183, "someone-else", Some("stale"));
    wait_reasons(
        &mut page,
        "executor example",
        "executor someone-else (stale)",
    );
    push(&site, 4184, "example", Some("stale"));
    wait_reasons(
        &mut page,
        "executor example (stale)",
        "executor someone-else (stale)",
    );

    push(&site, 4185, "example", None);
    wait_reasons(
        &mut page,
        "executor example",
        "executor someone-else (stale)",
    );

    push(&site, 4186, "example", Some("stale"));
    wait_reasons(
        &mut page,
        "executor example (stale)",
        "executor someone-else (stale)",
    );
    push(&site, 4187, "example", Some("live"));
    wait_reasons(
        &mut page,
        "executor example",
        "executor someone-else (stale)",
    );
}

/// A page script that hears each commit of the page's React tree as React DevTools does (its
/// global hook), and keeps in `window.__commits` what each drew again: every component that ran,
/// named by the first element it draws (a card by its slug, a column by its status, else the
/// element's id or tag and class). A component that bailed out, and what is under it, is not named.
const RENDERS: &str = r#"(() => {
  const commits = [];
  window.__commits = commits;
  const first = (fiber) => {
    for (let node = fiber.child; node !== null; node = node.sibling) {
      if (node.tag === 5) return node.stateNode;
      const found = first(node);
      if (found !== null) return found;
    }
    return null;
  };
  const name = (element) => {
    if (element === null) return "";
    if (element.dataset.slug) return `card ${element.dataset.slug}`;
    if (element.dataset.status) return `column ${element.dataset.status}`;
    if (element.id) return `#${element.id}`;
    return `${element.localName}.${element.className}`;
  };
  const drawn = (fiber, out) => {
    for (let node = fiber.child; node !== null; node = node.sibling) {
      const before = node.alternate;
      // A function component's or a memo's that ran (PerformedWork), or one mounted.
      if ([0, 11, 15].includes(node.tag) && (before === null || (node.flags & 1) !== 0)) {
        out.push(name(first(node)));
      }
      // Children React left as they were were not drawn again.
      if (before === null || node.child !== before.child) drawn(node, out);
    }
  };
  let renderers = 0;
  window.__REACT_DEVTOOLS_GLOBAL_HOOK__ = {
    supportsFiber: true,
    isDisabled: false,
    renderers: new Map(),
    inject(renderer) { renderers += 1; this.renderers.set(renderers, renderer); return renderers; },
    checkDCE() {},
    onScheduleFiberRoot() {},
    onCommitFiberUnmount() {},
    onPostCommitFiberRoot() {},
    setStrictMode() {},
    onCommitFiberRoot(_id, root) {
      const out = [];
      drawn(root.current, out);
      commits.push(out);
    },
  };
})()"#;

/// A live update to one card of the board draws that card again and its column (its count), and
/// nothing else of the board: the other cards, their rows and the other columns stay as they were.
#[test]
fn a_live_update_to_one_card_draws_only_that_card_and_its_column() {
    let site = site();
    let Some(mut page) = chrome() else { return };
    // Count only the title delta: an unrelated minute tick may legitimately repaint every age.
    // Freeze the page's clock at a minute boundary before the board mounts.
    page.call(
        "Page.addScriptToEvaluateOnNewDocument",
        json!({ "source": format!(
            "Date.now = (() => {{ const now = Math.floor(Date.now() / 60000) * 60000; return () => now; }})();\n{RENDERS}"
        ) }),
    );
    opened_board(&mut page, &site);
    assert!(
        page.wait_for("window.__commits.length > 0", SHOWN),
        "the page's React tree was never heard"
    );
    let from = page.eval("window.__commits.length");
    // The stand-in answers each column's read with its one listing, which never carries the rename
    // as the server's would, and a column read replays only the events heard since it began: one
    // that begins after the delta (a column that mounts near the screen late, or a read tried
    // again) draws the card back with its old title. Held until the delta's commit is read, so only
    // the delta draws the card and its new title stays.
    site.hold_route("/api/task-board", true);
    push_fields(
        &site,
        4183,
        "visual/ready",
        &json!({"title": "Example ready renamed"}),
    );
    let renamed = "document.querySelector('[data-slug=\"visual/ready\"] .taskcard-title')?.textContent === 'Example ready renamed'";
    assert!(page.wait_for(renamed, SHOWN), "the update was never drawn");
    // The commit that drew the new title, by what it drew of the board.
    let drawn = page.eval(&format!(
        "[...new Set(window.__commits.slice({from}).find(names => names.includes('card visual/ready')).filter(name => /^(card |column |#row-)/.test(name)))].sort()"
    ));
    assert_eq!(
        drawn,
        json!(["#row-visual/ready", "card visual/ready", "column ready"]),
        "{:?}",
        page.eval(&format!("window.__commits.slice({from})"))
    );
    site.hold_route("/api/task-board", false);
    // The stable column action still opens Cancelled after a live update and returns to stages.
    page.reveal("#column-done");
    page.eval(
        "document.querySelector('.column[data-status=done] [data-open-stage=cancelled]').click()",
    );
    assert!(page.wait_for(
        "document.querySelector('.column[data-status=cancelled] .taskcard') !== null",
        SHOWN
    ));
    page.eval("document.querySelector('.back-to-stages').click()");
    assert!(page.wait_for(
        "document.querySelector('.column[data-status=ready] .taskcard') !== null",
        SHOWN
    ));
}

#[test]
fn a_task_pages_role_chips_take_their_holders_health_from_its_session() {
    let site = site();
    let Some(mut page) = chrome() else { return };
    let count = opened(&mut page, &site, "/task/visual/in-progress");
    assert_eq!(count, 1, "{:?}", chips(&mut page));

    push(&site, 4183, "example", Some("stale"));
    every_chip_says(&mut page, count, "stale");

    push(&site, 4184, "example", None);
    every_chip_says(&mut page, count, "lost");
}

/// Push one `task-fields` change of `slug` at `version`.
fn push_fields(site: &Site, version: u64, slug: &str, fields: &Value) {
    site.push(
        version,
        &json!({"version":version,"changes":[{"region":"task-fields","data":{"key":slug,"fields":fields}}]})
            .to_string(),
    );
}
