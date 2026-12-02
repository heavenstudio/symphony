//! A task held for people on the release client's board (apps/symphony-web/src/board-held.tsx):
//! first in the `concept` column, before its tasks, marked held with its title, its author and its
//! priority, its brief once opened, and Pass on only for a reader the read says may pass it on. A
//! press posts the pass (`/api/held-task-pass`) once and stays pressed until it is answered, and
//! the card is gone then, before the feed's `held-tasks` region reads them again, and no read
//! brings it back. On a desk and a phone the card is drawn within the screen's width, and the link
//! a `held` notice carries (`/tasks#held-task-N`) opens the concept column with that card in view,
//! among many.
//!
//! With `SYMPHONY_HELD_SHOTS` naming a folder, the column is saved there with the card held, its
//! brief opened, at each width and in each scheme, the screen as a link to a card lands, at each
//! width, and the desk's as a pass is answered: a reader who may not direct agents files it only
//! under another Tailscale login, so it is pictured from the stand-in server.
use super::{SHOWN, STALL, chrome, chrome::Chrome, site::Site};
use serde_json::{Value, json};

const TITLE: &str = "Lamps on the wide page";
const BRIEF: &str = "141 lamps\nFar too many to validate.";

/// The board's columns: a task of the concept column's own, and one in review.
fn listing() -> Value {
    let task = |slug: &str, status: &str| {
        json!({"slug": slug, "title": format!("The task {slug}"), "body": "", "status": status,
            "priority": 2, "parent": null, "created_by": "owner", "created": 0.0,
            "updated": 0.0, "links": [], "depends": [], "roles": [], "instruction": false})
    };
    json!({"tasks": [task("inbox/older", "concept"), task("tools/example", "review")],
        "statuses": ["concept", "review"], "counts": [["concept", 1], ["review", 1]],
        "signoff": [], "next": null})
}

/// A task held for people: its number `id`, filed by ana under `title` at priority 1.
fn held(id: u32, title: &str) -> Value {
    json!({"id": id, "author": "ana", "title": title, "body": BRIEF, "priority": 1,
        "at": 1_800_000_000.0})
}

/// The board, holding ana's task for people, the reader passing held tasks on where `passes`.
fn served(passes: bool) -> Site {
    let site = crate::site();
    site.set_json("/api/task-board", &listing());
    site.set_json(
        symphony_api::HELD_TASKS_PATH,
        &json!({"held": [held(4, TITLE)], "passes": passes}),
    );
    site.set_json(
        symphony_api::HELD_TASK_PASS_ROUTE,
        &json!({"ok": true, "slug": "inbox/lamps-on-the-wide-page"}),
    );
    site
}

/// The concept column's own task, drawn as its card.
const OWN_CARD: &str =
    "document.querySelector('[data-status=concept] [data-slug=\"inbox/older\"]') !== null";

/// The desk's and the phone's screens.
const SCREENS: [(u32, u32, bool); 2] = [(1440, 900, false), (390, 844, true)];

/// The board opened on a screen `width` wide, its concept column shown: a phone mounts one stage,
/// chosen by its tab.
fn open(page: &mut Chrome, site: &Site, (width, height, mobile): (u32, u32, bool)) {
    page.viewport(width, height, mobile);
    page.open(&site.url("/tasks"));
    if mobile {
        page.reveal(".stage-tabs button");
        page.eval("[...document.querySelectorAll('.stage-tabs button')].find(button => button.textContent.startsWith('Concept')).click()");
    }
}

/// The held card as drawn, once it is: whether it is the column's first, its mark, title, author,
/// priority and controls, and whether it and the page stay within the screen's width.
fn card(page: &mut Chrome) -> Value {
    assert!(
        page.wait_for("document.querySelector('#held-task-4') !== null", SHOWN),
        "the held task was never drawn: {}",
        page.eval("document.querySelector('[data-status=concept]')?.textContent ?? '(no column)'")
    );
    page.eval(
        r#"(() => {
            const card = document.querySelector('#held-task-4');
            const box = card.getBoundingClientRect();
            const title = card.querySelector('.taskcard-title');
            return {
                first: document.querySelector('[data-status=concept] .taskcard') === card,
                mark: title.querySelector('.held-mark').textContent,
                title: title.lastChild.textContent,
                author: card.querySelector('.waiting-slug b').textContent,
                priority: card.querySelector('.prio').textContent,
                buttons: [...card.querySelectorAll('.task-wait button')].map(b => b.textContent),
                within: box.left >= 0 && box.right <= innerWidth + 0.5
                    && document.documentElement.scrollWidth <= innerWidth,
            };
        })()"#,
    )
}

/// The screen with the held card in it, saved as `NAME-WIDTH-light.png` and `NAME-WIDTH-dark.png`
/// in the folder `SYMPHONY_HELD_SHOTS` names; nothing without one. The scheme is put back as it
/// was.
fn shot(page: &mut Chrome, name: &str, width: u32) {
    let Some(folder) = std::env::var_os("SYMPHONY_HELD_SHOTS") else {
        return;
    };
    let folder = std::path::PathBuf::from(folder);
    std::fs::create_dir_all(&folder).unwrap();
    page.eval("document.querySelector('#held-task-4').scrollIntoView({block: 'center'})");
    for scheme in ["light", "dark"] {
        page.scheme(scheme);
        page.frames_with_fonts();
        // The colours' transitions into the scheme, finished.
        page.wait_for("document.getAnimations().length === 0", SHOWN);
        let file = folder.join(format!("{name}-{width}-{scheme}.png"));
        std::fs::write(file, page.screenshot()).unwrap();
    }
    page.call("Emulation.setEmulatedMedia", json!({"features": []}));
}

#[test]
fn a_held_task_is_first_in_the_concept_column_marked_held_with_pass_on_only_for_one_who_may() {
    for screen in SCREENS {
        let site = served(true);
        let Some(mut page) = chrome() else { return };
        open(&mut page, &site, screen);
        assert_eq!(
            card(&mut page),
            json!({"first": true, "mark": "held", "title": TITLE, "author": "ana",
                "priority": "p1", "buttons": ["Pass on"], "within": true}),
            "{screen:?}"
        );
        // Its brief opens as written, and no link leads to a task, as none is made yet.
        assert_eq!(
            page.eval("document.querySelectorAll('#held-task-4 a').length"),
            json!(0)
        );
        page.eval("document.querySelector('#held-task-4 .card-more').click()");
        assert!(
            page.wait_for(
                &format!(
                    "document.querySelector('#held-task-4 .held-text')?.textContent === {}",
                    json!(BRIEF)
                ),
                SHOWN
            ),
            "the brief never opened"
        );
        assert_eq!(card(&mut page)["within"], json!(true), "{screen:?} opened");
        assert_eq!(site.posts(), []);
        shot(&mut page, "held-task", screen.0);
    }
    let site = served(false);
    let Some(mut page) = chrome() else { return };
    open(&mut page, &site, SCREENS[0]);
    assert_eq!(
        card(&mut page)["buttons"],
        json!([]),
        "no control for one who may not press it"
    );
}

#[test]
fn pass_on_posts_once_and_the_card_goes_as_it_is_answered_and_stays_gone() {
    let site = served(true);
    let Some(mut page) = chrome() else { return };
    open(&mut page, &site, SCREENS[0]);
    card(&mut page);
    super::wait_for_feed(&site).expect("the page never followed the feed");
    assert!(
        page.wait_for(OWN_CARD, SHOWN),
        "the column's own card was never drawn"
    );
    site.hold_next(symphony_api::HELD_TASK_PASS_ROUTE);
    page.eval("document.querySelector('#held-task-4 .task-wait button').click()");
    assert!(
        page.wait_for(
            "document.querySelector('#held-task-4 .task-wait button').disabled",
            SHOWN
        ),
        "Pass on stays pressed while its post is unanswered"
    );
    // The button disables as it is pressed, before its post may have arrived: waited for.
    let posted = test_time::until("Pass on's post arriving", STALL, || {
        let posts = site.posts();
        if posts.is_empty() {
            page.pump(std::time::Duration::from_millis(25));
            return None;
        }
        Some(posts)
    })
    .unwrap_or_else(|stall| panic!("{stall}"));
    assert_eq!(
        posted,
        [(
            symphony_api::HELD_TASK_PASS_ROUTE.to_string(),
            json!({"id": 4})
        )]
    );
    // Answered, the card goes at once, its button with it: no read has been asked since.
    let reads = site.answers(symphony_api::HELD_TASKS_PATH).len();
    site.release_held();
    let gone = page.wait_for("document.querySelector('#held-task-4') === null", SHOWN);
    // The column's own card moves up in its place, drawn as it was.
    assert_eq!(page.eval(OWN_CARD), json!(true));
    page.frames_with_fonts();
    screen_shot(&mut page, "held-passed-1440");
    assert!(
        gone,
        "the card stayed after the pass: {}",
        page.eval("document.querySelector('#held-task-4')?.outerHTML")
    );
    assert_eq!(
        page.eval("document.querySelectorAll('[data-status=concept] button:disabled').length"),
        json!(0)
    );
    assert_eq!(site.answers(symphony_api::HELD_TASKS_PATH).len(), reads);
    // A read that still holds it, as one asked before the pass may, brings it back no more; one
    // held since is drawn.
    site.set_json(
        symphony_api::HELD_TASKS_PATH,
        &json!({"held": [held(4, TITLE), held(7, "Lamps on the narrow page")], "passes": true}),
    );
    site.push(
        4183,
        &json!({"version": 4183, "changes": [{"region": "held-tasks", "data": {}}]}).to_string(),
    );
    assert!(
        page.wait_for("document.querySelector('#held-task-7') !== null", SHOWN),
        "the board never read its held tasks again"
    );
    assert_eq!(
        page.eval("document.querySelector('#held-task-4')"),
        json!(null)
    );
    assert_eq!(site.posts().len(), 1);
}

/// How the card `#held-task-N` stands on the screen, once drawn: within its width, and its height
/// below the header.
fn landed(id: u32) -> String {
    format!(
        r#"(() => {{
            const card = document.getElementById('held-task-{id}');
            if (!card) return null;
            const box = card.getBoundingClientRect();
            const header = Math.max(0, document.querySelector('.app-header')?.getBoundingClientRect().bottom ?? 0);
            return {{
                inView: box.top >= header - 0.5 && box.bottom <= innerHeight + 0.5
                    && box.left >= -0.5 && box.right <= innerWidth + 0.5,
            }};
        }})()"#
    )
}

/// A `held` notice's link (`/tasks#held-task-N`) opens the board on its concept column, a phone's
/// Concept tab chosen over the Review it opens on, with card N in view among twelve held tasks
/// that run past the screen, on a desk and a phone, and it stays there as the page goes quiet.
/// Each screen is looked at, and pictured, before either is judged.
#[test]
fn a_held_notices_link_shows_its_card_among_many_on_a_desk_and_a_phone() {
    let many: Vec<Value> = (1..=12)
        .map(|id| held(id, &format!("Lamps of room {id}")))
        .collect();
    let mut landings = Vec::new();
    for screen in SCREENS {
        let site = served(true);
        site.set_json(
            symphony_api::HELD_TASKS_PATH,
            &json!({"held": many, "passes": true}),
        );
        let Some(mut page) = chrome() else { return };
        page.viewport(screen.0, screen.1, screen.2);
        page.open(&site.url("/tasks#held-task-11"));
        page.wait_for(&format!("{}?.inView === true", landed(11)), SHOWN);
        page.wait_for(OWN_CARD, SHOWN);
        page.frames_with_fonts();
        screen_shot(&mut page, &format!("held-link-{}", screen.0));
        let at = page.eval(&landed(11));
        let first = page.eval(&landed(1));
        page.pump(std::time::Duration::from_millis(600));
        let after = page.eval(&landed(11));
        let shown = page.eval(
            "[...document.querySelectorAll('.waiting-columns .column')].map(column => column.dataset.status)",
        );
        landings.push((screen, at, first, after, shown));
    }
    for (screen, at, first, after, shown) in landings {
        assert_eq!(
            at,
            json!({"inView": true}),
            "{screen:?}: the card is not in view (null: not drawn), the columns {shown}"
        );
        // The cards before it run past the screen: the board was scrolled to it.
        assert_eq!(
            first,
            json!({"inView": false}),
            "{screen:?}: twelve cards fit on the screen"
        );
        assert_eq!(after, at, "{screen:?}: the card moved away");
    }
}

/// The screen as it is, saved as `NAME.png` in the folder `SYMPHONY_HELD_SHOTS` names; nothing
/// without one.
fn screen_shot(page: &mut Chrome, name: &str) {
    let Some(folder) = std::env::var_os("SYMPHONY_HELD_SHOTS") else {
        return;
    };
    let folder = std::path::PathBuf::from(folder);
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join(format!("{name}.png"));
    std::fs::write(file, page.screenshot()).unwrap();
}
