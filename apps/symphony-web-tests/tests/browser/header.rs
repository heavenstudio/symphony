//! The header: one name for each of the Symphony's pages, the shown page lit and never named again
//! by a crumb, Appearance opened from it rather than from the chat sheet, one row on a desk however
//! long the crumbs, and on a phone two rows with the pages on one row that scrolls across what a
//! phone 390 wide does not hold.
use super::{READY, SHOWN, chrome, chrome::Chrome, look_parity, site, site::Site, texts};
use serde_json::json;

/// The Symphony's nine pages, then the stand-in project's own page under its plugin's label:
/// ten, three more than a phone 390 wide holds in view.
const PAGES: [&str; 10] = [
    "Home",
    "Queue",
    "Docs",
    "Board",
    "Reports",
    "Settings",
    "People",
    "Runs",
    "Agents",
    "⬡ lamps",
];

/// The stand-in server, answering a document, a task and their threads as well as the board.
fn content_site() -> Site {
    let site = site();
    let content = look_parity::responses();
    for path in [
        "/api/document",
        "/api/section",
        "/api/task-page",
        "/api/task-history",
        "/api/asks",
    ] {
        site.set_json(path, &content[path]);
    }
    site
}

fn open(page: &mut Chrome, site: &Site, path: &str, ready: &str) {
    page.open(&site.url(path));
    assert!(
        page.wait_for(
            &format!(
                "{READY} && document.querySelector({}) !== null && document.querySelector('#appearance') !== null",
                json!(ready)
            ),
            SHOWN
        ),
        "{path}: {}",
        page.eval("document.body ? document.body.innerText.slice(0, 1000) : '(no body)'")
    );
}

#[test]
fn every_page_lights_its_one_name_and_no_crumb_repeats_it() {
    let site = content_site();
    let Some(mut page) = chrome() else { return };
    page.viewport(1440, 900, false);
    for (path, ready, lit, crumbs) in [
        ("/", ".hero-title", "Home", &[][..]),
        ("/queue", "[data-ready=queue]", "Queue", &[]),
        ("/docs/", "[data-ready=folder]", "Docs", &[]),
        ("/tasks", ".waiting-board:not(.waiting-ghost)", "Board", &[]),
        ("/reports", "[data-ready=reports]", "Reports", &[]),
        ("/settings", "[data-ready=settings]", "Settings", &[]),
        ("/people", "[data-ready=people]", "People", &[]),
        ("/runs", "[data-ready=runs]", "Runs", &[]),
        ("/agents", ".agents", "Agents", &[]),
        (
            "/docs/look-parity.md",
            ".doc-card",
            "Docs",
            &["docs", "look-parity.md"],
        ),
    ] {
        open(&mut page, &site, path, ready);
        assert_eq!(texts(&mut page, ".app-pages a"), PAGES, "{path}");
        assert_eq!(
            texts(&mut page, ".app-pages a.active[aria-current=page]"),
            [lit],
            "{path}"
        );
        assert_eq!(
            texts(&mut page, "header .crumbs a, header .crumbs span"),
            crumbs,
            "{path}"
        );
        // A wide screen keeps the whole header on one line.
        assert_eq!(
            page.eval(
                "(() => { const mid = e => { const b = e.getBoundingClientRect(); return Math.round((b.top + b.bottom) / 2); }; return new Set([...document.querySelectorAll('.app-pages a, #appearance, #bell')].map(mid)).size; })()"
            ),
            json!(1),
            "{path}"
        );
    }
    open(&mut page, &site, "/task/visual/in-progress", "article.task");
    assert_eq!(texts(&mut page, ".app-pages a.active"), ["Board"]);
    open(
        &mut page,
        &site,
        "/tasks",
        ".waiting-board:not(.waiting-ghost)",
    );
    assert_eq!(texts(&mut page, ".page-head h1"), ["Board"]);
}

/// On a phone 390 wide the header is two rows, the buttons and then the pages on one row. The
/// first seven of the Symphony's nine pages show whole there, each shown with the row at its
/// start; the eighth, the ninth and a project's own page beyond them are reached by scrolling the
/// row across, shaded at the edge it continues past.
#[test]
fn on_a_phone_the_header_is_two_rows_and_its_pages_row_scrolls_a_project_s_more_shaded() {
    let site = content_site();
    let Some(mut page) = chrome() else { return };
    page.viewport_scaled(390, 844, 3, true);
    for (path, ready) in [
        ("/", ".hero-title"),
        ("/tasks", ".waiting-board:not(.waiting-ghost)"),
        ("/reports", "[data-ready=reports]"),
        ("/settings", "[data-ready=settings]"),
        ("/people", "[data-ready=people]"),
        ("/docs/look-parity.md", ".doc-card"),
    ] {
        open(&mut page, &site, path, ready);
        assert_eq!(
            page.eval(
                r#"(() => {
                    const box = e => e.getBoundingClientRect();
                    const mid = e => (box(e).top + box(e).bottom) / 2;
                    const bell = document.getElementById('bell'), look = document.getElementById('appearance');
                    const pages = document.querySelector('.app-pages');
                    const links = [...pages.querySelectorAll('a')];
                    const inView = l => box(l).width > 0 && box(l).left >= box(pages).left - 0.5 && box(l).right <= box(pages).right + 0.5;
                    const style = getComputedStyle(pages);
                    // The row fades, itself, at the one edge it continues past (phone_labels.rs).
                    const shaded = pages.dataset.overflow === 'end' && style.maskImage !== 'none' && style.backgroundImage === 'none';
                    pages.scrollLeft = 0;
                    const firstAtTheStart = inView(links[0]);
                    pages.scrollLeft = pages.scrollWidth;
                    const lastAtTheEnd = inView(links.at(-1));
                    pages.scrollLeft = 0;
                    const scrolls = style.overflowX === 'auto' && pages.scrollWidth > pages.clientWidth;
                    const wholeAtTheStart = links.filter(inView).length;
                    return {
                        buttonsShareARow: Math.abs(mid(bell) - mid(look)) < 2,
                        pagesBelowThem: box(pages).top >= box(bell).bottom,
                        pagesOnOneRow: new Set(links.map(l => Math.round(box(l).top))).size === 1,
                        scrolls,
                        shaded,
                        firstAtTheStart,
                        lastAtTheEnd,
                        wholeAtTheStart,
                        crumbsShown: [...document.querySelectorAll('.app-header .crumbs')].some(c => c.getClientRects().length > 0),
                        headerUnder100: box(document.querySelector('.app-header')).height < 100,
                    };
                })()"#
            ),
            json!({"buttonsShareARow":true,"pagesBelowThem":true,"pagesOnOneRow":true,"scrolls":true,"shaded":true,"firstAtTheStart":true,"lastAtTheEnd":true,"wholeAtTheStart":7,"crumbsShown":false,"headerUnder100":true}),
            "{path}"
        );
    }
}

/// A theme that picks the compact header keeps one row at every width: on a phone too narrow for
/// it the row scrolls across, and no page link is ever drawn over the Appearance or Activity
/// button. The server marks the page as `shell.rs` does (`data-layout-header`); the stand-in
/// server serves the plain page, so the test sets the same attribute.
#[test]
fn a_compact_header_on_a_phone_scrolls_one_row_and_never_draws_a_page_over_a_button() {
    let site = content_site();
    let Some(mut page) = chrome() else { return };
    for width in [390, 320] {
        page.viewport_scaled(width, 700, 3, true);
        for (path, ready) in [
            ("/", ".hero-title"),
            ("/tasks", ".waiting-board:not(.waiting-ghost)"),
        ] {
            open(&mut page, &site, path, ready);
            page.eval("document.documentElement.dataset.layoutHeader = 'compact'");
            let shown = page.eval(
                r#"(() => {
                    const box = e => e.getBoundingClientRect();
                    const header = document.querySelector('.app-header');
                    header.scrollLeft = 0;
                    const buttons = [...document.querySelectorAll('#appearance, #bell, .project-switch')].map(box);
                    const links = [...document.querySelectorAll('.app-pages a')].map(box);
                    const meet = (a, b) => a.left < b.right - 0.5 && b.left < a.right - 0.5 && a.top < b.bottom - 0.5 && b.top < a.bottom - 0.5;
                    const mids = [...links, ...buttons].map(b => (b.top + b.bottom) / 2);
                    const start = {
                        oneRow: Math.max(...mids) - Math.min(...mids) < 2,
                        pageOverAButton: links.some(l => buttons.some(b => meet(l, b))),
                        scrolls: getComputedStyle(header).overflowX === 'auto' && header.scrollWidth > header.clientWidth,
                    };
                    header.scrollLeft = header.scrollWidth;
                    const bell = box(document.getElementById('bell'));
                    return {...start, bellInViewAtTheEnd: bell.left >= 0 && bell.right <= innerWidth + 0.5};
                })()"#,
            );
            assert_eq!(
                shown,
                json!({"oneRow":true,"pageOverAButton":false,"scrolls":true,"bellInViewAtTheEnd":true}),
                "{width} {path}"
            );
        }
    }
}

/// The folders a document three folders deep sits in, each named long.
pub(super) const THREE: &str =
    "docs/product-architecture-decisions/client-rendering-strategy/navigation-and-header-layout";
/// Two folders more, as long.
pub(super) const FIVE: &str = "docs/product-architecture-decisions/client-rendering-strategy/navigation-and-header-layout/breadcrumb-overflow-behaviour/desktop-widths-and-phones";
/// The document's own name in either.
pub(super) const LONG_NAME: &str = "header-keeps-the-readers-name-in-the-bar.md";

/// A shown name as long as a name is shown.
pub(super) const LONGEST: &str = "Maximiliana Wolfeschlegelsteinhausenberger-Ostrowska";

/// The document at `path`, a heading and a sentence, as `/api/document` sends it.
fn trail_document(path: &str) -> serde_json::Value {
    let text = |words: &str| json!({"type": "text", "text": words});
    json!({
        "version": 3, "path": path, "title": "Trail", "waiting": [], "crumbs": [], "tasks": [],
        "cards": [], "threads": {},
        "headings": [{"level": 2, "anchor": "trail", "text": "Trail"}],
        "sections": [{"start": 1, "end": 2, "key": "trail", "hash": "trail", "part": 0,
            "blocks": [
                {"type": "heading", "level": 2, "anchor": "trail", "spans": [text("Trail")]},
                {"type": "paragraph", "spans": [text("A document deep in its folders.")]},
            ]}],
    })
}

/// What the header holds on the page shown: whether it is one row (a phone's first row, the pages
/// below it), the reader's name inside the bar and the window, the shown page whole in the pages'
/// row, nothing wider than the window, the crumbs each on one line, how many crumbs are cut at an
/// ellipsis and whether the page's own crumb is, and whether the pages scroll.
const HELD: &str = r#"(() => {
    const box = e => e.getBoundingClientRect();
    const mid = e => (box(e).top + box(e).bottom) / 2;
    const header = box(document.querySelector('.app-header'));
    const phone = innerWidth < 761;
    const first = [...document.querySelectorAll('.app-brand, #appearance, #bell, .app-you' + (phone ? '' : ', .app-pages, .crumbs'))];
    const you = box(document.querySelector('.app-you'));
    const pages = document.querySelector('.app-pages');
    const shown = document.querySelector('.app-pages a[aria-current=page]');
    const crumbs = document.querySelector('.app-header .crumbs');
    const drawn = crumbs !== null && crumbs.getClientRects().length > 0;
    const parts = drawn ? [...crumbs.children] : [];
    const line = drawn ? parseFloat(getComputedStyle(crumbs).lineHeight) : 0;
    const cut = e => e.scrollWidth > e.clientWidth;
    return {
        oneRow: first.every(e => Math.abs(mid(e) - mid(first[0])) < 2),
        nameInBar: you.width > 0 && you.top >= header.top && you.bottom <= header.bottom && you.left >= header.left && you.right <= Math.min(header.right, innerWidth),
        shownWhole: !shown.hasAttribute('data-cut') && box(shown).left >= box(pages).left - 0.5 && box(shown).right <= box(pages).right + 0.5,
        fits: document.documentElement.scrollWidth <= innerWidth,
        crumbsOnOneLine: parts.every(e => box(e).height < line * 1.5 + 8),
        crumbs: drawn ? (parts.length === 1 ? 1 : document.querySelectorAll('.app-header .crumbs a').length + 1) : 0,
        cut: parts.filter(cut).length,
        pageCrumbCut: drawn && cut(parts.at(-1)),
        pageCrumbShows: !drawn || box(parts.at(-1)).width >= 40,
        pagesScroll: pages.scrollWidth > pages.clientWidth,
    };
})()"#;

/// At 1920, 1440, 1280 and 1024 wide and on a phone, a document three and five folders deep
/// with long names keeps the header one row (a phone's first row), the reader's name in the bar
/// even when it is as long as a name is shown: the crumbs give way, the folders above the page
/// shortened at their end before the page's own name, and below their least the pages scroll.
/// A short trail keeps every crumb whole, the pages whole beside it.
#[test]
fn a_long_trail_gives_way_and_the_reader_s_name_stays_in_the_bar() {
    let site = site();
    site.serve_to(
        symphony_api::PersonName {
            name: "abcdefghijklmnopqrstuvwxyzabcdef".into(),
            shown: LONGEST.into(),
        },
        "/people#you",
    );
    for folders in [THREE, FIVE] {
        site.set_document(&trail_document(&format!("{folders}/{LONG_NAME}")));
    }
    site.set_document(&trail_document("docs/lamps/notes.md"));
    let Some(mut page) = chrome() else { return };
    // Each shown page, its trail cut where it cannot be whole, its name kept in the bar.
    let held = |crumbs: u64, cut: u64, page_crumb_cut: bool, pages_scroll: bool| {
        json!({"oneRow":true,"nameInBar":true,"shownWhole":true,"fits":true,"crumbsOnOneLine":true,
            "crumbs":crumbs,"cut":cut,"pageCrumbCut":page_crumb_cut,"pageCrumbShows":true,"pagesScroll":pages_scroll})
    };
    for (width, mobile) in [
        (1920, false),
        (1440, false),
        (1280, false),
        (1024, false),
        (390, true),
    ] {
        page.viewport(width, 900, mobile);
        for (folders, crumbs) in [(THREE, 5), (FIVE, 7)] {
            open(
                &mut page,
                &site,
                &format!("/{folders}/{LONG_NAME}"),
                "#trail",
            );
            let shown = page.eval(HELD);
            let expected = match width {
                // The page's name whole, the folders above it shortened at their end.
                1920 => held(crumbs, 1, false, false),
                // The page's name shortened too, and the pages whole beside them.
                1440 => held(crumbs, 2, true, false),
                // The pages scroll once the crumbs are down to their least.
                1024 => held(crumbs, 2, true, true),
                // A phone draws no crumbs, and its pages scroll on their own row.
                390 => held(0, 0, false, true),
                // Whether the pages scroll at 1280 is the fonts' to say, so the rest is held.
                _ => {
                    let mut at = held(crumbs, 2, true, false);
                    at["pagesScroll"] = shown["pagesScroll"].clone();
                    at
                }
            };
            assert_eq!(shown, expected, "{width} wide, {crumbs} crumbs");
            assert_eq!(
                texts(&mut page, "header .crumbs a, header .crumbs span"),
                format!("{folders}/{LONG_NAME}")
                    .split('/')
                    .collect::<Vec<_>>(),
                "{width} wide: every crumb keeps its whole name, cut or not"
            );
        }
    }
    // A short trail at 1440, read under a name of a usual length, looks as it did: every crumb
    // whole, the pages whole beside them.
    site.serve_to(
        symphony_api::PersonName {
            name: "owner".into(),
            shown: "owner".into(),
        },
        "/people#you",
    );
    page.viewport(1440, 900, false);
    open(&mut page, &site, "/docs/lamps/notes.md", "#trail");
    assert_eq!(page.eval(HELD), held(3, 0, false, false));
}

/// What the header holds beside the side panel open on the page, the Activity panel or the chat
/// sheet: whether it ends where the panel starts, is one row and holds every part of it in its
/// box, the shown page whole in the pages' row; how wide the crumbs are (null with none); whether
/// the reader's name is cut, no narrower than its least (3.5rem, with its padding and border) and
/// at it; whether the project's name beside the mark is whole; and whether the bell is drawn
/// alone, its name kept for a reader that is told it.
pub(super) const BESIDE_PANEL: &str = r#"(() => {
    const q = s => document.querySelector(s);
    const box = e => e.getBoundingClientRect();
    const mid = e => (box(e).top + box(e).bottom) / 2;
    const panel = q('#activity-panel') ?? q('#quick-sheet:not([hidden])');
    const header = box(q('.app-header'));
    const parts = [...document.querySelectorAll('.app-brand, .app-header > a, .app-pages, #appearance, #bell')];
    const you = q('.app-you');
    const style = getComputedStyle(you);
    const least = 3.5 * parseFloat(getComputedStyle(document.documentElement).fontSize)
        + parseFloat(style.paddingLeft) + parseFloat(style.paddingRight)
        + parseFloat(style.borderLeftWidth) + parseFloat(style.borderRightWidth);
    const pages = q('.app-pages');
    const shown = q('.app-pages a[aria-current=page]');
    const crumbs = q('.app-header .crumbs');
    const name = q('.app-brand span');
    return {
        pushed: panel !== null && header.right <= box(panel).left + 0.5,
        oneRow: parts.every(e => Math.abs(mid(e) - mid(parts[0])) < 2),
        inBar: parts.every(e => box(e).left >= header.left - 0.5 && box(e).right <= header.right + 0.5),
        shownWhole: !shown.hasAttribute('data-cut') && box(shown).left >= box(pages).left - 0.5 && box(shown).right <= box(pages).right + 0.5,
        crumbs: crumbs && Math.round(box(crumbs).width),
        nameCut: you.scrollWidth > you.clientWidth,
        nameAtLeast: box(you).width >= least - 0.5,
        nameAtItsLeast: Math.abs(box(you).width - least) < 1,
        brandWhole: name.scrollWidth <= name.clientWidth,
        bellAlone: parseFloat(getComputedStyle(q('#bell .bell-label')).fontSize) === 0,
    };
})()"#;

/// Before a page is opened: no chat sheet kept open from the page before (its draft, kept in the
/// browser by project), so the panel a case opens is the one open. The browser's first, blank page
/// has no storage.
pub(super) const NO_SHEET_KEPT: &str = "location.protocol === 'about:' || Object.keys(localStorage).filter(key => key.endsWith('review-quick-draft')).forEach(key => localStorage.removeItem(key))";

/// Open the side panel `panel` names on the page shown: the Activity panel from the bell, or the
/// chat sheet from its button.
pub(super) fn open_beside(page: &mut Chrome, panel: &str) {
    if panel == "#activity-panel" {
        page.eval("document.getElementById('bell').click()");
        assert!(page.wait_for(
            "document.querySelector('#activity-panel [aria-label=\"Close activity\"]') !== null",
            SHOWN
        ));
    } else {
        super::components::open_panel(page);
    }
    page.frames();
}

/// The header beside the side panel `panel` names, opened on the page shown (`open_beside`).
pub(super) fn beside_panel(page: &mut Chrome, panel: &str) -> serde_json::Value {
    open_beside(page, panel);
    page.eval(BESIDE_PANEL)
}

/// What the header holds beside the open side panel: whether it ends where the panel starts, is
/// one row, holds every part of it inside its padding and the lit page whole, and whether the bell
/// is drawn alone, with whether its name fits beside the rest: drawn again for the measure, the
/// header made no container of the step's for it and made one again before anything is painted,
/// the row then runs past the header's padding or not (null where the name was not drawn).
const SWEPT: &str = r#"(() => {
    const q = s => document.querySelector(s);
    const box = e => e.getBoundingClientRect();
    const mid = e => (box(e).top + box(e).bottom) / 2;
    const header = q('.app-header');
    const style = getComputedStyle(header);
    const start = box(header).left + parseFloat(style.paddingLeft) + parseFloat(style.borderLeftWidth);
    const end = box(header).right - parseFloat(style.paddingRight) - parseFloat(style.borderRightWidth);
    const parts = [...header.children].filter(e => e.getClientRects().length > 0);
    const inside = () => parts.every(e => box(e).left >= start - 0.5 && box(e).right <= end + 0.5);
    const panel = q('#activity-panel') ?? q('#quick-sheet:not([hidden])');
    const pages = q('.app-pages');
    const lit = q('.app-pages a[aria-current=page]');
    const alone = parseFloat(getComputedStyle(q('#bell .bell-label')).fontSize) === 0;
    const held = {
        pushed: panel !== null && box(header).right <= box(panel).left + 0.5,
        oneRow: parts.every(e => Math.abs(mid(e) - mid(parts[0])) < 2),
        inside: inside(),
        litWhole: !lit.hasAttribute('data-cut') && box(lit).left >= box(pages).left - 0.5 && box(lit).right <= box(pages).right + 0.5,
        alone,
    };
    let nameFits = held.inside;
    if (alone) {
        header.style.setProperty('container', 'none');
        const drawn = parseFloat(getComputedStyle(q('#bell .bell-label')).fontSize) > 0;
        nameFits = drawn ? inside() : null;
        header.style.removeProperty('container');
    }
    return {...held, nameFits};
})()"#;

/// The header beside the open side panel at each width of `widths`, read two frames after the
/// window is set to it: the widths where it does not end at the panel, keep one row with every
/// part inside its padding and the lit page whole, or draws the bell alone where its name fits
/// beside the rest, or with its name where it does not, each with what it held; then the widths
/// where the bell is drawn alone.
pub(super) fn sweep(
    page: &mut Chrome,
    widths: std::ops::RangeInclusive<u32>,
) -> (Vec<(u32, serde_json::Value)>, Vec<u32>) {
    let (mut wrong, mut alone) = (Vec::new(), Vec::new());
    for width in widths {
        page.viewport(width, 900, false);
        let held = page.eval(&format!(
            "new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve({SWEPT}))))"
        ));
        let bell_alone = held["alone"] == json!(true);
        let whole = ["pushed", "oneRow", "inside", "litWhole"]
            .iter()
            .all(|key| held[key] == json!(true));
        if !whole || held["nameFits"] != json!(!bell_alone) {
            wrong.push((width, held));
        }
        if bell_alone {
            alone.push(width);
        }
    }
    (wrong, alone)
}

/// The header beside an open panel as it is held: pushed aside, one row, every part in its box,
/// the shown page whole, the crumbs at `crumbs` wide (none: null), the reader's long name cut and
/// at its least or more (`at_least`, at it), the project's name whole or not, the bell alone or
/// not.
pub(super) fn beside(
    crumbs: Option<u64>,
    at_least: bool,
    brand_whole: bool,
    bell_alone: bool,
) -> serde_json::Value {
    json!({"pushed":true,"oneRow":true,"inBar":true,"shownWhole":true,"crumbs":crumbs,
        "nameCut":true,"nameAtLeast":true,"nameAtItsLeast":at_least,"brandWhole":brand_whole,
        "bellAlone":bell_alone})
}

/// Beside an open side panel on a narrow desk, 901 wide, the narrowest a panel pushes the header
/// aside at, and 1024, the header stays one row inside the width the panel leaves it, on a
/// document five folders deep and on the board, read under a name as long as a name is shown:
/// the crumbs drop out, the pages keep the shown page whole, and the reader's name shortens no
/// further than its least. At 901 the bell is drawn alone. With no projects switch beside it the
/// project's name keeps its room (projects.rs holds the row with the switch).
#[test]
fn beside_an_open_panel_the_header_keeps_one_row_the_name_and_the_shown_page() {
    let site = site();
    site.serve_to(
        symphony_api::PersonName {
            name: "abcdefghijklmnopqrstuvwxyzabcdef".into(),
            shown: LONGEST.into(),
        },
        "/people#you",
    );
    site.set_document(&trail_document(&format!("{FIVE}/{LONG_NAME}")));
    let document = format!("/{FIVE}/{LONG_NAME}");
    let Some(mut page) = chrome() else { return };
    for width in [901, 1024] {
        page.viewport(width, 900, false);
        for panel in ["#activity-panel", "#quick-sheet"] {
            for (path, ready, crumbs) in [
                (&document[..], "#trail", Some(0)),
                ("/tasks", ".waiting-board:not(.waiting-ghost)", None),
            ] {
                page.eval(NO_SHEET_KEPT);
                open(&mut page, &site, path, ready);
                assert_eq!(
                    beside_panel(&mut page, panel),
                    beside(crumbs, false, true, width == 901),
                    "{width} wide, {panel} open, {path}"
                );
            }
        }
    }
}

/// A project's own page under a label far wider than Settings, the widest of the Symphony's own.
pub(super) const LONG_LABEL: &str = "⬡ lamps, shades and their bulbs";

/// The width of the lit page.
const LIT_WIDTH: &str =
    "document.querySelector('.app-pages a[aria-current=page]').getBoundingClientRect().width";

/// Beside an open side panel at every width from 901 to 1120, with no projects switch, read under
/// a name as long as a name is shown, the header is one row, every part inside it and the lit page
/// whole, and the bell is drawn alone only where its name does not fit beside the rest: never with
/// Settings lit, and with a project's own page of a long label lit only at the narrowest.
#[test]
fn beside_an_open_panel_the_bell_keeps_its_name_wherever_the_row_holds_it() {
    let site = site();
    site.serve_to_with(
        symphony_api::PersonName {
            name: "abcdefghijklmnopqrstuvwxyzabcdef".into(),
            shown: LONGEST.into(),
        },
        "/people#you",
        |view| view.nav[0].label = LONG_LABEL.into(),
    );
    // The project's own page, which its plugin's link lights.
    site.set_document(&trail_document("docs/lamps/LAMPS.md"));
    let Some(mut page) = chrome() else { return };
    let mut settings = 0.0;
    for (path, ready, lit) in [
        ("/settings", "[data-ready=settings]", "Settings"),
        ("/docs/lamps/LAMPS.md", "#trail", LONG_LABEL),
    ] {
        for panel in ["#activity-panel", "#quick-sheet"] {
            page.viewport(901, 900, false);
            page.eval(NO_SHEET_KEPT);
            open(&mut page, &site, path, ready);
            assert_eq!(texts(&mut page, ".app-pages a[aria-current=page]"), [lit]);
            let width = page.eval(LIT_WIDTH).as_f64().unwrap();
            if lit == "Settings" {
                settings = width;
            } else {
                assert!(width > settings + 66.0, "{width} against Settings' {settings}");
            }
            open_beside(&mut page, panel);
            let (wrong, alone) = sweep(&mut page, 901..=1120);
            assert_eq!(wrong, [], "{panel} open, {path}");
            if lit == "Settings" {
                assert_eq!(alone, [] as [u32; 0], "{panel} open, {path}");
            } else {
                assert!(
                    alone.first() == Some(&901) && alone.len() < 220,
                    "{panel} open, {path}: alone at {alone:?}"
                );
            }
        }
    }
}

#[test]
fn appearance_opens_from_the_header_and_the_chat_sheet_no_longer_holds_it() {
    let site = content_site();
    let Some(mut page) = chrome() else { return };
    page.viewport(1440, 900, false);
    open(
        &mut page,
        &site,
        "/tasks",
        ".waiting-board:not(.waiting-ghost)",
    );
    assert_eq!(
        page.eval(
            "({label: document.getElementById('appearance').getAttribute('aria-label'), expanded: document.getElementById('appearance').getAttribute('aria-expanded'), panel: window.reviewPanelReady === true})"
        ),
        json!({"label":"Appearance","expanded":"false","panel":false}),
        "the button is drawn with the page and loads nothing until it is used"
    );
    page.eval("document.getElementById('appearance').click()");
    assert!(page.wait_for(
        "document.querySelector('#appearance-panel[role=dialog] .theme-menu [data-theme-action=import]') !== null && document.getElementById('appearance').getAttribute('aria-expanded') === 'true'",
        SHOWN
    ));
    assert_eq!(
        texts(&mut page, "#appearance-panel [data-theme-action]"),
        ["Import shadcn theme…", "Default theme"]
    );
    // The panel hangs under its button, inside the window.
    let under_its_button = "(() => { const p = document.getElementById('appearance-panel').getBoundingClientRect(), b = document.getElementById('appearance').getBoundingClientRect(); return p.top >= b.bottom && p.top <= b.bottom + 16 && p.right <= innerWidth && p.left >= 0; })()";
    assert_eq!(page.eval(under_its_button), json!(true));
    // A notice above the header pushes the button down, and scrolling moves it: the panel follows.
    page.eval("document.getElementById('appearance').click()");
    assert!(page.wait_for(
        "document.getElementById('appearance-panel') === null",
        SHOWN
    ));
    page.eval(
        "(() => { const notice = document.createElement('div'); notice.style.height = '180px'; document.body.prepend(notice); const tail = document.createElement('div'); tail.style.height = '2000px'; document.body.append(tail); })()",
    );
    page.eval("document.getElementById('appearance').click()");
    assert!(page.wait_for(
        "document.getElementById('appearance-panel') !== null",
        SHOWN
    ));
    assert_eq!(page.eval(under_its_button), json!(true), "under a notice");
    page.eval("scrollTo(0, 100)");
    assert!(
        page.wait_for(&format!("scrollY === 100 && {under_its_button}"), SHOWN),
        "scrolled"
    );
    page.eval("scrollTo(0, 0)");
    // Activity and Appearance share the top right: opening one closes the other.
    page.eval("document.getElementById('bell').click()");
    assert!(page.wait_for(
        "document.getElementById('activity-panel') !== null && document.getElementById('appearance-panel') === null && document.getElementById('appearance').getAttribute('aria-expanded') === 'false'",
        SHOWN
    ));
    page.eval("document.getElementById('appearance').click()");
    assert!(page.wait_for(
        "document.getElementById('appearance-panel') !== null && document.getElementById('activity-panel') === null && document.getElementById('bell').getAttribute('aria-expanded') === 'false'",
        SHOWN
    ));
    page.eval(
        "document.querySelector('#appearance-panel [aria-label=\"Close appearance\"]').click()",
    );
    assert!(page.wait_for(
        "document.getElementById('appearance-panel') === null && document.activeElement === document.getElementById('appearance')",
        SHOWN
    ));
    page.eval("document.getElementById('quick-open').click()");
    assert!(page.wait_for(
        "document.querySelector('#quick-sheet:not([hidden]) [role=tab]') !== null",
        SHOWN
    ));
    assert_eq!(
        page.eval("document.querySelector('#quick-sheet .theme-menu, #quick-sheet [aria-label=Appearance]') === null"),
        json!(true),
        "the chat sheet holds the chat and the new task alone"
    );
    // The open sheet takes the window's right edge and pushes the header aside: the panel still
    // hangs under its button, beside the sheet rather than over it.
    page.eval("document.getElementById('appearance').click()");
    assert!(page.wait_for(
        "document.getElementById('appearance-panel') !== null",
        SHOWN
    ));
    assert_eq!(
        page.eval(
            "(() => { const p = document.getElementById('appearance-panel').getBoundingClientRect(), s = document.getElementById('quick-sheet').getBoundingClientRect(); return p.right <= s.left + 0.5; })()"
        ),
        json!(true),
        "beside the open sheet"
    );
    assert_eq!(
        page.eval(under_its_button),
        json!(true),
        "with the sheet open"
    );
}
