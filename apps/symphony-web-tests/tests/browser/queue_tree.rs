//! The tree of what waits on the owner in the review queue (apps/symphony-web/src/queue.tsx,
//! docs/workflow/analysis/card-dependencies.md, card `card-dependency-queue-tree-2`, A): the release
//! client against the stand-in server answering a queue in the order the server makes
//! (`symphony::postpone::mixed`, tested there), each waiting card naming what it waits on. The
//! roots alone are ranked, a rank filled where lines leave it; each card under one is a line of its
//! title with no Later, its document said where it is not its parent's; each line ends in an arrow
//! at the title it leads to, from the middle of a rank or from under a card's words; a card under
//! two roots takes a line from each; a chain steps in a level; and no rule parts the rows a line
//! runs across. A root's row leaves out the count of cards waiting on it that the server says, and
//! a screen reader hears a card under others after the cards its lines come from. A topic that
//! holds a waiting card and not its root shows it ranked, saying what it waits on. Each on a desk
//! and a phone, in light and dark, within the screen's width.
//!
//! With `SYMPHONY_QUEUE_TREE_SHOTS` naming a folder, each queue drawn is saved there, whole.
use super::{SHOWN, chrome, chrome::Chrome, site::Site};
use serde_json::{Value, json};

type Screen = (&'static str, u32, u32, bool, &'static str);

const SCREENS: [Screen; 4] = [
    ("wide", 1440, 900, false, "light"),
    ("phone", 390, 844, true, "light"),
    ("wide", 1440, 900, false, "dark"),
    ("phone", 390, 844, true, "dark"),
];

/// A card of `doc` waiting on the owner, waiting on the cards `after` names.
fn card(doc: &str, title: &str, slug: &str, after: &[&str]) -> Value {
    let (doc_title, why) = match doc.rsplit('/').next().unwrap() {
        "dreaming.md" => ("Dreaming and the refactor review", "design"),
        "settings-page.md" => ("A Settings page", "design"),
        "header-names.md" => ("The header", "design"),
        "boards-and-projects.md" => ("Boards and projects", "design"),
        "blueprints.md" => ("Blueprints", "design call"),
        _ => ("The board at a glance", "design call"),
    };
    json!({"slug": slug, "doc": doc, "doc_title": doc_title, "title": title, "why": why,
           "after": after})
}

const DREAMING: &str = "docs/workflow/analysis/dreaming.md";
const SETTINGS: &str = "docs/product/analysis/settings-page.md";
const HEADER: &str = "docs/design/analysis/header-names.md";
const BOARDS: &str = "docs/product/analysis/boards-and-projects.md";

/// The queue the server sends for the approved pictures' cards: a root of three, a root of one in
/// another folder, a card under two roots, a chain of three, and a card alone.
fn waiting() -> Value {
    let first = format!("{DREAMING}#dream-first-step");
    let shape = format!("{SETTINGS}#settings-page-shape");
    let names = format!("{HEADER}#header-page-names");
    let appearance = format!("{HEADER}#header-appearance");
    let boards = format!("{BOARDS}#boards-per-project");
    let projects = format!("{BOARDS}#projects-per-repository");
    json!([
        card(
            "docs/product/analysis/board-design.md",
            "A task board should say what is stuck, on whom and for how long.",
            "board-at-a-glance",
            &[]
        ),
        card(DREAMING, "What comes first.", "dream-first-step", &[]),
        card(
            DREAMING,
            "A dream (a task that reads the closed tasks and changes what they show should change) and a refactor review…",
            "dream-trigger",
            &[&first]
        ),
        card(
            DREAMING,
            "What a dream or a refactor review may change by itself, through the ordinary review and landing, with no…",
            "dream-applied-kinds",
            &[&first]
        ),
        card(
            SETTINGS,
            "When a change can be given to half the tasks, the board would split the next tasks 50/50 by a hash of their…",
            "dream-experiments",
            &[&first]
        ),
        card(
            SETTINGS,
            "You asked for a Settings page that turns things on and off.",
            "settings-page-shape",
            &[]
        ),
        card(
            SETTINGS,
            "If the Settings page may change a preference for the whole project (a model, a limit, Herdr on or off), the…",
            "settings-page-project-save",
            &[&shape]
        ),
        card(
            HEADER,
            "The header names each page once, in words alone (the ⌂ ☰ ▦ ◉ icons go), and every link to a page uses the…",
            "header-page-names",
            &[]
        ),
        card(
            HEADER,
            "Appearance moves out of the chat sheet into the header: a round ◑ button, left of Activity, opens a small…",
            "header-appearance",
            &[]
        ),
        card(
            HEADER,
            "On a phone the header is two rows and never more: Projects, the ◑ Appearance button (third card) and…",
            "header-on-a-phone",
            &[&names, &appearance]
        ),
        card(
            BOARDS,
            "Today a project has one board because the board is kept in its repository.",
            "boards-per-project",
            &[]
        ),
        card(
            BOARDS,
            "If each project has one board, a repository with two kinds of work (a game and its web service, say) needs…",
            "projects-per-repository",
            &[&boards]
        ),
        card(
            "docs/product/analysis/blueprints.md",
            "How a project remembers the blueprint it follows.",
            "blueprint-record",
            &[&projects]
        ),
    ])
}

/// [`waiting`] with each card's reason as the server says it: how many cards wait on it.
fn said() -> Value {
    let mut cards = waiting();
    let keys: Vec<String> = (cards.as_array().unwrap().iter())
        .map(|card| {
            format!(
                "{}#{}",
                card["doc"].as_str().unwrap(),
                card["slug"].as_str().unwrap()
            )
        })
        .collect();
    let list = cards.as_array_mut().unwrap();
    for (card, key) in (0..list.len()).zip(&keys) {
        let gated = (list.iter())
            .filter(|other| other["after"].as_array().unwrap().contains(&json!(key)))
            .count();
        if gated > 0 {
            let s = if gated == 1 { "" } else { "s" };
            list[card]["why"] = json!(format!("design · gates {gated} card{s}"));
        }
    }
    cards
}

fn site() -> Site {
    let site = super::site();
    site.set_json(
        "/api/queue",
        &json!({"waiting": said(), "spot_check": [], "agent": [], "branches": []}),
    );
    site.set_json("/api/postponed", &json!([]));
    site
}

fn screen(chrome: &mut Chrome, width: u32, height: u32, mobile: bool) {
    chrome.call(
        "Emulation.setDeviceMetricsOverride",
        json!({"width":width,"height":height,"deviceScaleFactor":if mobile { 3 } else { 1 },"mobile":mobile}),
    );
}

/// The whole page saved as `NAME-SCREEN-SCHEME.png` in the folder `SYMPHONY_QUEUE_TREE_SHOTS`
/// names; nothing without one. The window is put back as it was.
fn shot(chrome: &mut Chrome, name: &str, (screen_name, width, height, mobile, scheme): Screen) {
    let Some(folder) = std::env::var_os("SYMPHONY_QUEUE_TREE_SHOTS") else {
        return;
    };
    let folder = std::path::PathBuf::from(folder);
    std::fs::create_dir_all(&folder).unwrap();
    let tall = chrome
        .eval("Math.ceil(document.documentElement.scrollHeight)")
        .as_u64()
        .unwrap() as u32;
    screen(chrome, width, tall.max(height), mobile);
    chrome.frames_with_fonts();
    chrome.wait_for("document.getAnimations().length === 0", SHOWN);
    std::fs::write(
        folder.join(format!("{name}-{screen_name}-{scheme}.png")),
        chrome.screenshot(),
    )
    .unwrap();
    screen(chrome, width, height, mobile);
}

fn open(chrome: &mut Chrome, site: &Site) {
    chrome.open(&site.url("/queue"));
    assert!(
        chrome.wait_for(
            "document.documentElement.dataset.navigation === 'ready' && document.querySelector('[data-ready=queue] #you [data-card]') !== null && document.fonts.status === 'loaded'",
            SHOWN
        ),
        "{}",
        chrome.eval("document.body ? document.body.innerText.slice(0, 1000) : '(no body)'")
    );
    // Every row drawn, as a reader scrolling down the group draws it.
    chrome
        .eval("document.querySelectorAll('#you li[data-card]').forEach(li => li.scrollIntoView())");
    assert!(chrome.wait_for(
        "[...document.querySelectorAll('#you li[data-card]')].every(li => li.querySelector('.queue-row'))",
        SHOWN
    ));
    chrome.frames_with_fonts();
}

/// What the group of cards waiting on the owner draws, and how each line meets what it joins: for
/// each card its slug, its rank (filled or not), how far in, whether a rule parts it from the row
/// before, its buttons and its document's word; for each line, by how many px its arrow's tip
/// misses its title's start and the middle of its first line, and a rank's line its rank's middle;
/// and whether a line from under a card starts below all its words.
fn drawn(chrome: &mut Chrome) -> Value {
    chrome.eval(
        r#"(() => {
            const near = (a, b) => Math.round(Math.abs(a - b));
            const rows = [...document.querySelectorAll('#you li[data-card]')];
            const misses = [];
            for (const li of rows) {
                const a = li.querySelector('.queue-row a');
                const title = a.getBoundingClientRect();
                const middle = title.top + parseFloat(getComputedStyle(a).lineHeight) / 2;
                for (const rail of li.querySelectorAll('.queue-rail[data-kind=into]')) {
                    const arrow = getComputedStyle(rail, '::after');
                    const box = rail.getBoundingClientRect();
                    const tip = box.right + parseFloat(arrow.borderLeftWidth);
                    misses.push(near(title.left, tip + 4) + near(box.bottom - 1, middle));
                }
                const rank = li.querySelector('.queue-rank');
                const from = li.querySelector('.queue-rail[data-kind=rank]');
                if (rank && from) {
                    const r = rank.getBoundingClientRect();
                    const f = from.getBoundingClientRect();
                    misses.push(near(f.left + 1, (r.left + r.right) / 2));
                }
                const under = li.querySelector('.queue-rail[data-kind=under]');
                if (under) {
                    const words = li.querySelector('.queue-row > div').getBoundingClientRect();
                    misses.push(under.getBoundingClientRect().top >= words.bottom - 1 ? 0 : 99);
                }
            }
            return {
                heading: document.querySelector('#you h2').textContent,
                rows: rows.map(li => [
                    li.dataset.card.slice(li.dataset.card.indexOf('#') + 1),
                    li.querySelector('.queue-rank')?.textContent ?? null,
                    li.querySelector('.queue-rank')?.dataset.gates === 'true',
                    Number(li.dataset.depth),
                    getComputedStyle(li).borderTopWidth !== '0px',
                    li.querySelectorAll('button').length,
                    li.querySelector('.queue-doc')?.textContent ?? null,
                ]),
                reasons: [...document.querySelectorAll('#you .queue-rank + div > p')].map(p => p.textContent),
                misses: Math.max(0, ...misses),
                lines: document.querySelectorAll('#you .queue-rail').length,
                within: document.documentElement.scrollWidth <= innerWidth,
            };
        })()"#,
    )
}

/// What a screen reader hears for the first element `selector` names: Chrome's accessible name.
fn heard(chrome: &mut Chrome, selector: &str) -> Value {
    let document = chrome.call("DOM.getDocument", json!({"depth": 0}));
    let node = chrome.call(
        "DOM.querySelector",
        json!({"nodeId": document["root"]["nodeId"], "selector": selector}),
    );
    let tree = chrome.call(
        "Accessibility.getPartialAXTree",
        json!({"nodeId": node["nodeId"], "fetchRelatives": false}),
    );
    tree["nodes"][0]["name"]["value"].clone()
}

/// The title [`waiting`] gives the card `slug`.
fn title(slug: &str) -> String {
    let cards = waiting();
    let card = (cards.as_array().unwrap().iter()).find(|card| card["slug"] == slug);
    card.unwrap()["title"].as_str().unwrap().to_string()
}

#[test]
fn the_queue_draws_each_root_with_the_cards_waiting_on_it_under_it() {
    let Some(mut chrome) = chrome() else { return };
    let site = site();
    for at in SCREENS {
        let (_, width, height, mobile, scheme) = at;
        screen(&mut chrome, width, height, mobile);
        chrome.scheme(scheme);
        open(&mut chrome, &site);
        let drawn = drawn(&mut chrome);
        assert_eq!(
            drawn["rows"],
            json!([
                ["board-at-a-glance", "1", false, 0, false, 1, null],
                ["dream-first-step", "2", true, 0, true, 1, null],
                ["dream-trigger", null, false, 1, false, 0, null],
                ["dream-applied-kinds", null, false, 1, false, 0, null],
                [
                    "dream-experiments",
                    null,
                    false,
                    1,
                    false,
                    0,
                    "A Settings page"
                ],
                ["settings-page-shape", "3", true, 0, true, 1, null],
                ["settings-page-project-save", null, false, 1, false, 0, null],
                ["header-page-names", "4", true, 0, true, 1, null],
                ["header-appearance", "5", true, 0, false, 1, null],
                ["header-on-a-phone", null, false, 1, false, 0, null],
                ["boards-per-project", "6", true, 0, true, 1, null],
                ["projects-per-repository", null, false, 1, false, 0, null],
                ["blueprint-record", null, false, 2, false, 0, "Blueprints"],
            ]),
            "{width} {scheme}"
        );
        assert_eq!(drawn["heading"], "Waiting on you (13)");
        assert_eq!(
            drawn["reasons"],
            json!([
                "The board at a glance · design call",
                "Dreaming and the refactor review · design",
                "A Settings page · design",
                "The header · design",
                "The header · design",
                "Boards and projects · design",
            ]),
            "{width} {scheme}"
        );
        assert_eq!(
            heard(
                &mut chrome,
                "#you [data-card$='#header-on-a-phone'] .queue-row a"
            ),
            json!(format!(
                "{}, after {}, {}",
                title("header-on-a-phone"),
                title("header-page-names"),
                title("header-appearance")
            )),
            "{width} {scheme}"
        );
        assert_eq!(
            heard(
                &mut chrome,
                "#you [data-card$='#dream-first-step'] .queue-row a"
            ),
            json!(title("dream-first-step")),
            "{width} {scheme}"
        );
        assert_eq!(drawn["misses"], 0, "{width} {scheme}: {drawn}");
        assert_eq!(drawn["within"], true, "{width} {scheme}");
        shot(&mut chrome, "queue", at);
    }
    chrome.call("Emulation.setEmulatedMedia", json!({"features": []}));
}

#[test]
fn a_topic_holding_a_waiting_card_and_not_its_root_ranks_it_saying_what_it_waits_on() {
    let Some(mut chrome) = chrome() else { return };
    let site = site();
    screen(&mut chrome, 390, 844, true);
    chrome.scheme("light");
    open(&mut chrome, &site);
    chrome.eval("document.querySelector('#you [data-category=product]').click()");
    assert!(chrome.wait_for(
        "document.querySelector('#you .queue-filter-count')?.textContent === 'Showing 7 of 13'",
        SHOWN
    ));
    let drawn = drawn(&mut chrome);
    assert_eq!(
        drawn["rows"][1],
        json!(["dream-experiments", "2", false, 0, true, 1, null])
    );
    let after = chrome.eval(
        "(() => { const a = document.querySelector('#you [data-card$=dream-experiments] .queue-after a'); return [a.closest('.queue-after').textContent, new URL(a.href).pathname + new URL(a.href).hash]; })()",
    );
    assert_eq!(
        after,
        json!([
            "after dream-first-step",
            "/docs/workflow/analysis/dreaming.md#dream-first-step"
        ])
    );
    assert_eq!(drawn["misses"], 0, "{drawn}");
    assert_eq!(drawn["within"], true);
    shot(
        &mut chrome,
        "queue-product",
        ("phone", 390, 844, true, "light"),
    );
}
