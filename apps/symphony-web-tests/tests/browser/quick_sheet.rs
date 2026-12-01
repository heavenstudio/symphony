//! What the `+` sheet draws by what its reader may do from it (docs/workflow/REVIEW.md, "Asking"),
//! the release client against the stand-in server serving a person a board named: one who may
//! speak and may not direct agents files a task (`ProjectView::may_quick`) and may not chat
//! (`ProjectView::may_chat`), so their `+` says it adds a task, and its sheet opens on the Add task
//! tab alone, a draft left on the chat's tab included, and files the task by `/api/quick-task`
//! with nothing asked. Before, the server said such a reader might not use the sheet at all, and
//! the page drew no `+`.
//!
//! With `SYMPHONY_QUICK_SHOTS` naming a folder, each state is saved there at each width and in each
//! scheme: a visitor who is not the person at the machine reaches a server only under another
//! Tailscale login, so their page is pictured from the stand-in server.

use super::{SHOWN, chrome, chrome::Chrome, site, site::Site};
use serde_json::json;

/// The desk's and the phone's screens, by the names their pictures take.
const SCREENS: [(&str, u32, u32, bool); 2] =
    [("wide", 1440, 900, false), ("phone", 390, 844, true)];

fn screen(chrome: &mut Chrome, width: u32, height: u32, mobile: bool) {
    chrome.call(
        "Emulation.setDeviceMetricsOverride",
        json!({"width":width,"height":height,"deviceScaleFactor":if mobile { 3 } else { 1 },"mobile":mobile}),
    );
}

/// The window as it is, saved as `NAME-SCREEN-light.png` and `NAME-SCREEN-dark.png` in the folder
/// `SYMPHONY_QUICK_SHOTS` names; nothing without one. The scheme is put back as it was.
fn shot(chrome: &mut Chrome, name: &str, screen_name: &str) {
    let Some(folder) = std::env::var_os("SYMPHONY_QUICK_SHOTS") else {
        return;
    };
    let folder = std::path::PathBuf::from(folder);
    std::fs::create_dir_all(&folder).unwrap();
    for scheme in ["light", "dark"] {
        chrome.scheme(scheme);
        chrome.frames_with_fonts();
        // The colours' transitions into the scheme, finished.
        chrome.wait_for("document.getAnimations().length === 0", SHOWN);
        std::fs::write(
            folder.join(format!("{name}-{screen_name}-{scheme}.png")),
            chrome.screenshot(),
        )
        .unwrap();
    }
    chrome.call("Emulation.setEmulatedMedia", json!({"features": []}));
}

/// The board's page served to bo, a person a board named, the view changed by `may`.
fn served_to_bo(site: &Site, may: impl FnOnce(&mut symphony_api::ProjectView)) {
    let bo = symphony_api::PersonName {
        name: "bo".into(),
        shown: "Bo".into(),
    };
    site.serve_to_with(bo, "/people#person-bo", may);
}

fn type_into(page: &mut Chrome, field: &str, text: &str) {
    page.eval(&format!(
        "(() => {{ const t = document.querySelector({}); \
         Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(t, {}); \
         t.dispatchEvent(new Event('input', {{bubbles: true}})); }})()",
        json!(field),
        json!(text)
    ));
}

/// One who may add a task and not chat has a `+` named for adding a task, at each width: its sheet
/// opens on the Add task tab alone, with the words of a draft left on the chat's tab kept, and
/// sends the task to `/api/quick-task`, asking nothing. Where they may do neither, as the server
/// said of them before, the page draws no `+`.
#[test]
fn one_who_may_add_a_task_and_not_chat_files_it_from_the_add_task_tab_alone() {
    let site = site();
    site.set_json("/api/quick-task", &json!({"slug":"inbox/phone-header"}));
    let Some(mut page) = chrome() else { return };
    // A draft this device left on the chat's tab, as one who may chat leaves it.
    page.call(
        "Page.addScriptToEvaluateOnNewDocument",
        json!({"source": "localStorage.setItem('review-quick-draft', JSON.stringify({open:false,task:false,text:'The header is cut off',priority:'2'}));"}),
    );
    for (filed, (name, width, height, mobile)) in SCREENS.into_iter().enumerate() {
        screen(&mut page, width, height, mobile);
        served_to_bo(&site, |view| {
            view.may_quick = false;
            view.may_chat = false;
        });
        page.open(&site.url("/tasks"));
        assert!(page.wait_for("document.querySelector('.app-header') !== null", SHOWN));
        page.frames_with_fonts();
        assert_eq!(
            page.eval("document.getElementById('quick-open') === null"),
            json!(true),
            "{name}: no + for one who may not add a task"
        );
        shot(&mut page, "before", name);

        served_to_bo(&site, |view| view.may_chat = false);
        page.open(&site.url("/tasks"));
        assert!(page.wait_for("document.getElementById('quick-open') !== null", SHOWN));
        page.frames_with_fonts();
        assert_eq!(
            page.eval("document.getElementById('quick-open').getAttribute('aria-label')"),
            json!("Add a task"),
            "{name}"
        );
        shot(&mut page, "plus", name);
        page.eval("document.getElementById('quick-open').click()");
        assert!(page.wait_for(
            "document.querySelector('#quick-sheet:not([hidden]) #quick-title') !== null",
            SHOWN
        ));
        assert_eq!(
            page.eval(
                "({sheet: document.getElementById('quick-sheet').getAttribute('aria-label'), \
                  tabs: [...document.querySelectorAll('#quick-sheet [role=tab]')] \
                    .map(t => [t.textContent, t.getAttribute('aria-selected')]), \
                  panels: document.querySelectorAll('#quick-sheet [role=tabpanel]').length, \
                  chat: document.getElementById('quick-chat-panel') !== null, \
                  text: document.getElementById('quick-text').value})"
            ),
            json!({"sheet": "Add a task", "tabs": [["Add task", "true"]], "panels": 1,
                   "chat": false, "text": "The header is cut off"}),
            "{name}"
        );
        type_into(&mut page, "#quick-title", "Phone header");
        page.frames_with_fonts();
        shot(&mut page, "sheet", name);
        page.eval("document.querySelector('#quick-sheet form').requestSubmit()");
        assert!(
            page.wait_for(
                "document.querySelector('#quick-sheet a[href=\"/task/inbox/phone-header\"]') !== null \
                 && document.getElementById('quick-title').value === ''",
                SHOWN
            ),
            "{name}"
        );
        let posts = site.posts();
        assert_eq!(
            posts.len(),
            filed + 1,
            "{name}: one task, nothing asked: {posts:?}"
        );
        let (route, body) = posts.last().unwrap();
        assert_eq!(route, "/api/quick-task", "{name}");
        assert_eq!(
            (&body["title"], &body["body"], &body["page"]),
            (
                &json!("Phone header"),
                &json!("The header is cut off"),
                &json!("/tasks")
            ),
            "{name}"
        );
    }
}
