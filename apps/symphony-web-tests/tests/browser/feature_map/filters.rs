//! The map's overview, comparison controls and searchable feature table at both layout sizes.
use super::super::{chrome, chrome::Chrome, components::key, visible};
use super::{MAP_ROUTE, SCREENS, activate, map_site};
use serde_json::json;

fn select(page: &mut Chrome, key: &str, value: &str) {
    let selector = format!("select[data-key='{key}']");
    page.until(&format!("the visible {key} selector"), &visible(&selector));
    page.eval(&format!(
        "(() => {{ const control = document.querySelector({selector:?}); control.value = {value:?};
        control.dispatchEvent(new Event('change', {{bubbles: true}})); }})()"
    ));
}

fn search(page: &mut Chrome, query: &str) {
    page.until("the search field", &visible("#q"));
    page.eval(&format!(
        "(() => {{ const input = document.getElementById('q'); input.value = {query:?};
        input.dispatchEvent(new Event('input', {{bubbles: true}})); }})()"
    ));
}

/// Check the counter as well as the rows, so an empty table that has yet to draw cannot pass.
fn expect_rows(page: &mut Chrome, ids: &[&str]) {
    let mut expected = ids.to_vec();
    expected.sort_unstable();
    let counter = format!("{} row{}", ids.len(), if ids.len() == 1 { "" } else { "s" });
    page.until(
        &format!("the filtered table to show {counter}: {expected:?}"),
        &format!(
            "document.querySelector('.filters > span')?.textContent === {counter:?} &&
            JSON.stringify(Array.from(document.querySelectorAll('table.feat tbody button[data-id]'),
                button => button.dataset.id).sort()) === JSON.stringify({})",
            json!(expected)
        ),
    );
}

/// The overview's table has five relationship counts for each of the two systems.
fn session_counts(page: &mut Chrome) -> serde_json::Value {
    page.eval(
        "(() => { const row = [...document.querySelectorAll('table.counts tbody tr')]
            .find(row => row.cells[0].textContent === 'Agent sessions');
        const values = Array.from(row.cells).slice(1).map(cell => Number(cell.textContent));
        return [values.slice(0, 5), values.slice(5)].map(side => side.reduce((a, b) => a + b, 0));
        })()",
    )
}

#[test]
fn overview_changes_comparison_pair_and_opens_an_area_on_desktop_and_phone() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url(&format!("{MAP_ROUTE}#v=overview")));
        page.until(
            "the linked overview and its counts control",
            "document.querySelector('[data-view=overview][aria-selected=true]') !== null &&
             document.querySelector('button[data-key=counts]') !== null",
        );
        let headings =
            "Array.from(document.querySelectorAll('.ov-head strong'), el => el.textContent)";
        assert_eq!(page.eval(headings), json!(["The Symphony", "T3 Code"]));
        activate(&mut page, "button[data-key=counts]");
        assert_eq!(session_counts(&mut page), json!([32, 51]));

        if phone {
            select(&mut page, "pairs", "ork-pc");
        } else {
            activate(&mut page, "button[data-key='pair:ork-pc']");
        }
        assert_eq!(page.eval(headings), json!(["Orkas", "Paperclip"]));
        assert_eq!(session_counts(&mut page), json!([26, 68]));

        if phone {
            activate(&mut page, "button.ov-row[aria-label^='Agent sessions:']");
        } else {
            activate(
                &mut page,
                "button.seg[aria-label^='Agent sessions, Orkas:']",
            );
        }
        assert_eq!(
            page.eval("document.querySelector('.match h2').textContent"),
            json!("Agent sessions")
        );
        if phone {
            select(&mut page, "area", "knowledge-memory");
        } else {
            activate(&mut page, "button[data-key='area:knowledge-memory']");
        }
        assert_eq!(
            page.eval("document.querySelector('.match h2').textContent"),
            json!("Knowledge and memory"),
        );
        assert_eq!(
            page.eval("Array.from(document.querySelectorAll('.match .cols > div:not(:empty)'), column => column.textContent)"),
            json!(["Orkas · 21", "Paperclip · 12"]),
        );
        for id in [
            "ork:conversations.chat-history-tool",
            "pc:learning-memory-evals.reflection-coach",
        ] {
            assert_eq!(
                page.eval(&format!(
                    "document.querySelector('.match button[data-id=\"{id}\"]') !== null"
                )),
                true,
                "{id}"
            );
        }
    }
}

#[test]
fn search_and_table_filters_intersect_and_clear_on_desktop_and_phone() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    const COACH: &str = "pc:learning-memory-evals.reflection-coach";
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url(&format!("{MAP_ROUTE}#v=overview")));
        search(&mut page, "CoAcH ReFlEcTiOn");
        expect_rows(&mut page, &["pc:agents-org.built-in-agents", COACH]);
        assert_eq!(
            page.eval("document.querySelector('[data-view=table]').getAttribute('aria-selected')"),
            "true"
        );

        select(&mut page, "filter:sys", "pc");
        select(&mut page, "filter:dom", "knowledge-memory");
        expect_rows(&mut page, &[COACH]);
        select(&mut page, "filter:kind", "conflict");
        expect_rows(&mut page, &[COACH]);
        select(&mut page, "filter:sys", "ork");
        expect_rows(&mut page, &[]);
        select(&mut page, "filter:sys", "pc");
        expect_rows(&mut page, &[COACH]);

        search(&mut page, "");
        expect_rows(
            &mut page,
            &[
                COACH,
                "pc:learning-memory-evals.para-memory-skill",
                "pc:pc-plugins-mcp-tools.memory-connectors",
                "pc:workspaces-git.agent-personal-files",
            ],
        );
        select(&mut page, "filter:kind", "same");
        expect_rows(&mut page, &[]);
        select(&mut page, "filter:kind", "");
        select(&mut page, "filter:dom", "");
        select(&mut page, "filter:sys", "");
        page.until(
            "the unfiltered feature count and the first 400 rows",
            "document.querySelector('.filters > span')?.textContent.startsWith('1,619 rows') &&
             document.querySelectorAll('table.feat tbody tr').length === 400",
        );
    }
}

#[test]
fn the_table_searches_internals_modules_and_extension_points_on_desktop_and_phone() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url(MAP_ROUTE));
        activate(&mut page, "button[data-view=table]");

        select(&mut page, "filter:what", "internals");
        search(&mut page, "cache-stable order");
        expect_rows(&mut page, &["ork:agents-commander.prompt-assembly"]);

        select(&mut page, "filter:what", "modules");
        expect_rows(&mut page, &[]);
        search(&mut page, "native callbacks and outbox");
        expect_rows(&mut page, &["sym:mod:callbacks"]);
        activate(&mut page, "table.feat button[data-id='sym:mod:callbacks']");
        page.until(
            "the selected module and its source path",
            "document.querySelector('.det h3')?.textContent === 'Native callbacks and outbox' &&
             document.querySelector('.det code')?.textContent === 'crates/tasks/src/store/callbacks.rs'",
        );
        key(&mut page, "Escape", "Escape", 27);
        page.until(
            "closing the module restores its filtered result and focus",
            "!new URLSearchParams(location.hash.slice(1)).has('f') &&
             document.activeElement.dataset.id === 'sym:mod:callbacks' &&
             document.getElementById('q').value === 'native callbacks and outbox'",
        );

        select(&mut page, "filter:what", "seams");
        search(&mut page, "Terminal multiplexer trait (Hc)");
        page.until(
            "the matching extension point and its code location",
            "document.querySelector('.filters > span')?.textContent === '1 row' &&
             document.querySelector('table.feat tbody .nm span')?.textContent === 'Terminal multiplexer trait (Hc)' &&
             document.querySelector('table.feat tbody code')?.textContent === 'crates/tasks/src/launch/hc.rs'",
        );
    }
}
