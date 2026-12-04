//! Follow a recorded Orkas dependency using both the details and the dependency layers.
use super::super::{chrome, chrome::Chrome, components::key};
use super::{MAP_ROUTE, SCREENS, activate, map_site};
use serde_json::json;

const AREA: &str = "v=area&p=sym-ork&d=agent-roles";
const CREATE: &str = "ork:agents-commander.agent-create-manual";
const CREATE_NAME: &str = "Create an agent by hand";
const SPEC: &str = "ork:agents-commander.agent-spec";
const SPEC_NAME: &str = "Named agent definition (agent.json)";

fn expect_selection(page: &mut Chrome, view: &str, id: &str, name: &str) {
    page.until(
        &format!("{name} selected in {view}, with its details and shareable URL"),
        &format!(
            "(() => {{ const p = new URLSearchParams(location.hash.slice(1));
            return p.get('v') === {view:?} && p.get('p') === 'sym-ork' &&
                p.get('d') === 'agent-roles' && p.get('f') === {id:?} &&
                document.querySelector('.views [aria-selected=true]')?.dataset.view === {view:?} &&
                document.querySelector('.chip[aria-pressed=true]')?.dataset.id === {id:?} &&
                document.querySelector('.det h3')?.textContent === {name:?}; }})()"
        ),
    );
}

fn follow_detail(page: &mut Chrome, relation: &str, name: &str) {
    let control = format!(
        "Array.from(document.querySelectorAll('.det h4'))
        .find(h => h.textContent === {relation:?})?.nextElementSibling?.querySelectorAll('button')"
    );
    let label = format!("{name} (Orkas)");
    let target = format!(
        "Array.from({control} ?? []).find(b => b.querySelector('span')?.textContent === {label:?})"
    );
    page.until(
        &format!("{relation} includes {name}"),
        &format!("Boolean({target})"),
    );
    page.eval(&format!("{target}.focus()"));
    key(page, "Enter", "Enter", 13);
}

#[test]
fn selection_and_dependency_links_open_the_same_feature_from_its_url() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url(&format!("{MAP_ROUTE}#{AREA}")));
        activate(&mut page, &format!(".match [data-id='{CREATE}']"));
        expect_selection(&mut page, "area", CREATE, CREATE_NAME);
        assert_eq!(
            page.eval("Array.from(document.querySelectorAll('.det .implementation-code code'), e => e.textContent)"),
            json!([
                "src/main/features/agents.ts",
                "src/renderer/modules/agents.js"
            ])
        );

        follow_detail(&mut page, "Depends on", SPEC_NAME);
        expect_selection(&mut page, "area", SPEC, SPEC_NAME);
        if phone {
            page.until(
                "focus in the details sheet",
                "document.activeElement.matches('.det.sheet .close')",
            );
        } else {
            page.until(
                "focus on the dependency in the map",
                &format!("document.activeElement.dataset.id === {SPEC:?}"),
            );
        }
        follow_detail(&mut page, "Needed by", CREATE_NAME);
        expect_selection(&mut page, "area", CREATE, CREATE_NAME);
        let shared = page.eval("location.href").as_str().unwrap().to_owned();

        // A new document opens the copied link without the previous page's in-memory selection.
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&shared);
        expect_selection(&mut page, "area", CREATE, CREATE_NAME);
        if phone {
            page.until(
                "the direct URL moves focus inside the sheet",
                "document.activeElement.matches('.det.sheet .close')",
            );
        }
        key(&mut page, "Escape", "Escape", 27);
        expect_closed(&mut page, CREATE);
    }
}

#[test]
fn dependency_layers_move_the_chosen_feature_in_both_directions() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url(&format!("{MAP_ROUTE}#{AREA}")));
        activate(&mut page, "[data-view=rests]");
        page.until(
            "the dependency landing explains how to choose a feature",
            "document.querySelector('.rest h2')?.textContent === 'What rests on what' &&
             document.querySelector('.rest .blurb')?.textContent.includes('what it needs and what needs it') &&
             document.querySelector('.det h3')?.textContent === 'Nothing chosen'",
        );
        assert_eq!(page.eval("(() => { const column = [...document.querySelectorAll('.hubs h3')]
            .find(h => h.textContent === 'Orkas').parentElement;
            const first = column.querySelector('button');
            return [first.dataset.id, first.querySelector('span').textContent, first.querySelector('b').textContent]; })()"),
            json!(["ork:mod:project-tasks", "To-do store and tool (module)", "15"]));
        activate(&mut page, ".hub[data-id='ork:mod:project-tasks']");
        page.until("the landing module opens its dependencies",
            "document.querySelector('.rest h2')?.textContent === 'To-do store and tool' &&
             document.querySelector('.layers [aria-label=Chosen] .chip')?.dataset.id === 'ork:mod:project-tasks'");
        page.eval(&format!(
            "location.hash = 'v=rests&p=sym-ork&d=agent-roles&f={CREATE}'"
        ));
        expect_selection(&mut page, "rests", CREATE, CREATE_NAME);
        for (layer, id, name) in [
            ("Needs", SPEC, SPEC_NAME),
            ("Needed by", CREATE, CREATE_NAME),
        ] {
            activate(
                &mut page,
                &format!(".layers [aria-label='{layer}'] [data-id='{id}']"),
            );
            expect_selection(&mut page, "rests", id, name);
            assert_eq!(
                page.eval(
                    "document.querySelector('.layers [aria-label=Chosen] .chip')?.dataset.id"
                ),
                json!(id)
            );
            assert_eq!(
                page.eval("document.querySelector('.rest h2').textContent"),
                json!(name)
            );
            assert_eq!(
                page.eval("document.querySelector('.det.sheet') === null"),
                json!(true)
            );
        }
    }
}

fn expect_closed(page: &mut Chrome, id: &str) {
    page.until(
        "the same area, with the sheet closed and focus on its feature",
        &format!(
            "document.querySelector('.views [aria-selected=true]')?.dataset.view === 'area' &&
            !new URLSearchParams(location.hash.slice(1)).has('f') &&
            document.querySelector('.det.sheet, .chip[aria-pressed=true]') === null &&
            document.activeElement.dataset.id === {id:?}"
        ),
    );
}

#[test]
fn wide_inline_selection_replaces_the_entry_and_linked_features_follow_browser_history() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    page.viewport(1440, 900, false);
    page.open(&site.url(&format!("{MAP_ROUTE}#{AREA}")));
    let original_length = page.eval("history.length").as_u64().unwrap();
    activate(&mut page, &format!(".match [data-id='{CREATE}']"));
    expect_selection(&mut page, "area", CREATE, CREATE_NAME);
    assert_eq!(page.eval("history.length"), json!(original_length));
    assert_eq!(
        page.eval(
            "getComputedStyle(document.querySelector('.det')).position !== 'fixed' &&
        !document.querySelector('.det .close').checkVisibility()"
        ),
        json!(true)
    );

    // Following a second shareable URL is a navigation, even though choosing a chip was not.
    page.eval(&format!("location.hash = '{AREA}&f={SPEC}'"));
    expect_selection(&mut page, "area", SPEC, SPEC_NAME);
    assert_eq!(page.eval("history.length"), json!(original_length + 1));
    page.eval("history.back()");
    expect_selection(&mut page, "area", CREATE, CREATE_NAME);
    page.eval("history.forward()");
    expect_selection(&mut page, "area", SPEC, SPEC_NAME);
    key(&mut page, "Escape", "Escape", 27);
    expect_closed(&mut page, SPEC);
    assert_eq!(page.eval("history.length"), json!(original_length + 1));
}

#[test]
fn phone_sheet_traps_tab_and_restores_selection_and_focus_on_history_navigation() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    page.viewport(390, 844, true);
    page.open(&site.url(&format!("{MAP_ROUTE}#{AREA}")));
    activate(&mut page, &format!(".match [data-id='{CREATE}']"));
    expect_selection(&mut page, "area", CREATE, CREATE_NAME);
    let at_close = "document.activeElement.matches('.det.sheet .close')";
    page.until("the sheet's first control is focused", at_close);

    // Shift-Tab at the first control wraps to the last, and Tab wraps back.
    for kind in ["keyDown", "keyUp"] {
        page.call(
            "Input.dispatchKeyEvent",
            json!({"type": kind, "key": "Tab", "code": "Tab",
            "windowsVirtualKeyCode": 9, "modifiers": 8}),
        );
    }
    page.until("focus wraps to the last control in the sheet",
        "document.activeElement === Array.from(document.querySelectorAll('.det.sheet button')).at(-1)");
    key(&mut page, "Tab", "Tab", 9);
    page.until("Tab wraps back to Close", at_close);

    page.eval("history.back()");
    expect_closed(&mut page, CREATE);
    page.eval("history.forward()");
    expect_selection(&mut page, "area", CREATE, CREATE_NAME);
    page.until("Forward restores focus inside the sheet", at_close);
    key(&mut page, "Enter", "Enter", 13);
    expect_closed(&mut page, CREATE);
    page.eval("history.forward()");
    expect_selection(&mut page, "area", CREATE, CREATE_NAME);
    key(&mut page, "Escape", "Escape", 27);
    expect_closed(&mut page, CREATE);
}
