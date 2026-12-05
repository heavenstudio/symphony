//! Exercise the standalone comparison map and its published graph through their document URLs.
use super::{Site, chrome, chrome::Chrome, components::key, site, visible};
use std::path::Path;

mod atlas;
mod card;
mod filters;
mod graph;
mod graph_recommendations;
mod navigation;
mod recommendations;
mod report;
mod report_images;
mod sandbox;
mod screenshot_catalog;

const MAP_ROUTE: &str = "/docs/product/analysis/merge-feature-map/feature-map.html?raw";
const SCREENS: [(u32, u32, bool); 2] = [(1440, 900, false), (390, 844, true)];

fn activate(page: &mut Chrome, selector: &str) {
    page.until(
        &format!("the visible {selector} control"),
        &visible(selector),
    );
    page.eval(&format!("document.querySelector({selector:?}).focus()"));
    key(page, "Enter", "Enter", 13);
}

fn map_site() -> Site {
    let site = site();
    let (html, _) = MAP_ROUTE.split_once('?').unwrap();
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    site.set_html_page(
        html,
        &std::fs::read_to_string(folder.join(&html[1..])).expect("read the published feature map"),
    );
    let report = "/docs/product/analysis/merge-evaluation/presentation.html";
    site.set_html_page(
        report,
        &std::fs::read_to_string(folder.join(&report[1..]))
            .expect("read the published evaluation presentation"),
    );
    let graph = "/docs/product/analysis/merge-feature-map/feature-graph.json";
    site.set_file(
        graph,
        std::fs::read(folder.join(&graph[1..])).expect("read the published feature graph"),
        "application/json",
    );
    site
}

/// The sandboxed map embeds the data it can read offline. Its downloadable research data must
/// describe the same nodes, locations and relationships.
#[test]
fn the_standalone_map_embeds_the_published_graph() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    page.open(&site.url(MAP_ROUTE));
    let matches = page.eval(
        r#"(async () => {
            const response = await fetch('feature-graph.json');
            if (!response.ok || !response.headers.get('content-type')?.includes('application/json')) return false;
            const embedded = document.querySelector('script#feature-graph[type="application/json"]');
            return embedded !== null &&
                JSON.stringify(JSON.parse(embedded.textContent)) === JSON.stringify(await response.json());
        })()"#,
    );
    assert_eq!(matches, true, "the embedded and downloadable graphs differ");
}
