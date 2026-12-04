//! Real neighborhood edges, app/discovery filters and exact inspector copy from published data.
use super::super::{chrome, chrome::Chrome, components::key};
use super::{MAP_ROUTE, SCREENS, activate, map_site};
use serde_json::{Value, json};

const CREATE: &str = "ork:agents-commander.agent-create-manual";
const SPEC: &str = "ork:agents-commander.agent-spec";
const TERMINAL: &str = "sym:board-agents.launch-terminal";
const TERMINAL_SUMMARY: &str = "Starts an agent in its own terminal and working copy to do or review a task. Using Pi requires the project's Pi extension.";

fn search(page: &mut Chrome, query: &str) {
    page.eval(&format!("(() => {{ const q = document.querySelector('#q'); q.value = {query:?}; q.dispatchEvent(new Event('input')); }})()"));
    page.until(
        "the exact graph query",
        &format!("new URLSearchParams(location.hash.slice(1)).get('q') === {query:?}"),
    );
}

fn selected(page: &mut Chrome, id: &str) {
    page.until("the selected graph node and its exact source-backed explanation", &format!(r#"(() => {{
        const id = {id:?}; const graph = JSON.parse(document.querySelector('#feature-graph').textContent);
        const node = graph.nodes.find(n => n.id === id);
        const summaries = JSON.parse(document.querySelector('#feature-summaries').textContent);
        const point=document.querySelector('.star-node[aria-pressed=true]');
        const checked=point
            ? point.dataset.id === id && JSON.parse(document.querySelector('#feature-similarity').textContent).concepts.find(c=>c.id===point.dataset.conceptId)?.features.includes(id)
            : document.querySelector('.graph-node[aria-pressed=true]')?.dataset.id === id;
        return checked &&
            document.querySelector('.det h3')?.textContent === node.name &&
            document.querySelector('.det .what')?.textContent === summaries[id] &&
            document.querySelector('.det .source-description')?.textContent === node.what &&
            new URLSearchParams(location.hash.slice(1)).get('f') === id;
    }})()"#));
}

fn actual_click(page: &mut Chrome, selector: &str, phone: bool) {
    page.eval(&format!(
        "document.querySelector({selector:?}).scrollIntoView({{block:'center'}})"
    ));
    if phone {
        page.call(
            "Emulation.setTouchEmulationEnabled",
            json!({"enabled":true}),
        );
        page.tap(selector);
        return;
    }
    let point = page.eval(&format!("(() => {{ const r=document.querySelector({selector:?}).getBoundingClientRect(); return [r.x+r.width/2,r.y+r.height/2]; }})()"));
    for kind in ["mousePressed", "mouseReleased"] {
        page.call(
            "Input.dispatchMouseEvent",
            json!({"type":kind,"x":point[0],"y":point[1],"button":"left","clickCount":1}),
        );
    }
}

fn graph_ready(page: &mut Chrome) {
    page.until("the graph's labeled nodes and visible real edges", "document.querySelector('[data-view=graph][aria-selected=true]') !== null && document.querySelectorAll('.graph-node').length > 1 && document.querySelectorAll('.graph-canvas path').length > 0");
}

#[test]
fn nodes_are_clickable_and_related_selection_has_back_and_deep_links() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url(&format!("{MAP_ROUTE}#v=graph&map=links")));
        graph_ready(&mut page);
        assert_eq!(
            page.eval("document.querySelectorAll('.app-toggles [aria-pressed=true]').length"),
            4
        );
        assert_eq!(
            page.eval("document.querySelector('#meta').textContent"),
            "1,619 features · 43 internals · 4 apps"
        );
        actual_click(
            &mut page,
            &format!(".graph-node[data-id='{CREATE}']"),
            phone,
        );
        selected(&mut page, CREATE);
        key(&mut page, "Escape", "Escape", 27);
        page.until("Escape returns focus to its graph node", &format!("document.querySelector('.det .what') === null && document.activeElement.dataset.id === {CREATE:?}"));
        activate(&mut page, &format!(".graph-node[data-id='{SPEC}']"));
        selected(&mut page, SPEC);
        // The dependency node is a recorded edge, not an inferred similarity.
        assert_eq!(page.eval(&format!("JSON.parse(document.querySelector('#feature-graph').textContent).edges.some(e => e.a === {CREATE:?} && e.b === {SPEC:?} && e.r === 'depends')")), true);
        page.eval("history.back()");
        page.until("Back restores the previous graph with its details closed", &format!("new URLSearchParams(location.hash.slice(1)).get('r') === {CREATE:?} && !document.querySelector('.det .what')"));
        page.eval("history.forward()");
        selected(&mut page, SPEC);
        let shared = page
            .eval("document.querySelector('#graph-link').value")
            .as_str()
            .unwrap()
            .to_owned();
        assert!(shared.contains("?raw#"), "raw link was lost: {shared}");
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&shared);
        selected(&mut page, SPEC);
        assert_eq!(
            page.eval("document.documentElement.scrollWidth <= innerWidth"),
            true
        );

        page.eval(&format!("location.hash = 'v=graph&f={TERMINAL}'"));
        selected(&mut page, TERMINAL);
        assert_eq!(
            page.eval("document.querySelector('.det .what').textContent"),
            TERMINAL_SUMMARY
        );
        if phone {
            activate(&mut page, ".source-evidence summary");
            key(&mut page, "Tab", "Tab", 9);
            assert_ne!(page.eval("document.activeElement.tagName"), "BODY");
        }
    }
}

#[test]
fn apps_missing_and_partial_filters_follow_recorded_relations_and_restore_history() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url(&format!("{MAP_ROUTE}#v=graph&map=links")));
        graph_ready(&mut page);
        activate(&mut page, "[data-key='mode:missing']");
        page.until("missing features include Orkas manual creation", &format!("document.querySelector('.graph-node[data-id={CREATE:?}]') !== null && new URLSearchParams(location.hash.slice(1)).get('mode') === 'missing'"));
        // This missing-from-Symphony feature also has a Paperclip counterpart.
        assert_eq!(page.eval(&format!("(() => {{ const e=JSON.parse(document.querySelector('#feature-graph').textContent).edges; return !e.some(e=>(e.a === {CREATE:?} && e.b.startsWith('sym:')) || (e.b === {CREATE:?} && e.a.startsWith('sym:'))) && e.some(e=>(e.a === {CREATE:?} && e.b.startsWith('pc:')) || (e.b === {CREATE:?} && e.a.startsWith('pc:'))); }})()")), true);
        activate(&mut page, "[data-key='mode:partial']");
        assert_eq!(
            page.eval("new URLSearchParams(location.hash.slice(1)).get('mode')"),
            "partial"
        );
        // Recompute the exact matching count from source edges and the recorded strongest kind.
        assert_eq!(page.eval(r#"(() => { const g=JSON.parse(document.querySelector('#feature-graph').textContent);
            const ranks=['conflict','partial','same','complements'];
            const expected=g.nodes.filter(n=>n.d==='agent-roles' && n.s!=='sym' && n.k!=='m').filter(n=>{
                const kinds=g.edges.filter(e=>e.r!=='depends' && ((e.a===n.id && e.b.startsWith('sym:')) || (e.b===n.id && e.a.startsWith('sym:')))).map(e=>e.r);
                return ranks.find(r=>kinds.includes(r))==='partial'; }).length;
            return document.querySelector('.graph-status').textContent.startsWith(expected+' matching records'); })()"#), true);
        for id in ["sym", "t3", "ork", "pc"] {
            activate(&mut page, &format!("[data-key='app:{id}']"));
        }
        assert_eq!(
            page.eval("document.querySelectorAll('.graph-node').length"),
            0
        );
        assert_eq!(
            page.eval("document.querySelector('.empty').textContent"),
            "Choose an app to see its features."
        );
        activate(&mut page, "[data-key='mode:all']");
        activate(&mut page, "[data-key='app:sym']");
        page.until("only Symphony nodes are drawn", "document.querySelectorAll('.graph-node').length > 0 && Array.from(document.querySelectorAll('.graph-node')).every(n=>n.dataset.system==='sym')");
        search(&mut page, "unfindable-silver-hare-226");
        assert_eq!(
            page.eval("document.querySelector('.graph-status').textContent"),
            "0 matching records · Search across all areas"
        );
        page.eval("history.back()");
        page.until("Back restores app selection and clears the search", "document.querySelector('#q').value === '' && Array.from(document.querySelectorAll('.app-toggles [aria-pressed=true]')).map(n=>n.dataset.key).join() === 'app:sym' && document.querySelector('.graph-node') !== null");
        search(&mut page, "board-agents.launch-terminal");
        activate(&mut page, &format!(".result[data-id='{TERMINAL}']"));
        selected(&mut page, TERMINAL);
    }
}

#[test]
fn summaries_cover_every_published_record_and_graph_code_reports_runtime_coverage() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    page.call("Profiler.enable", json!({}));
    page.call(
        "Profiler.startPreciseCoverage",
        json!({"callCount":true,"detailed":true}),
    );
    page.open(&site.url(&format!("{MAP_ROUTE}#v=graph&map=links")));
    graph_ready(&mut page);
    assert_eq!(page.eval(r#"(() => { const nodes=JSON.parse(document.querySelector('#feature-graph').textContent).nodes;
        const summaries=JSON.parse(document.querySelector('#feature-summaries').textContent);
        return [nodes.length,Object.keys(summaries).length,nodes.every(n=>typeof summaries[n.id]==='string' && summaries[n.id].trim().length>0)]; })()"#),json!([1662,1662,true]));
    activate(&mut page, &format!(".graph-node[data-id='{CREATE}']"));
    key(&mut page, "Escape", "Escape", 27);
    activate(&mut page, "[data-key='mode:missing']");
    activate(&mut page, "[data-key='graph:unique']");
    search(&mut page, "no-record-silver-hare-226");
    let coverage = page.call("Profiler.takePreciseCoverage", json!({}));
    let functions: Vec<&Value> = coverage["result"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| {
            s["url"]
                .as_str()
                .is_some_and(|u| u.contains("feature-map.html"))
        })
        .flat_map(|s| s["functions"].as_array().unwrap())
        .collect();
    for name in [
        "graphWords",
        "graphRows",
        "graphNeighbors",
        "renderGraph",
        "readHash",
        "writeHash",
        "featurePictures",
    ] {
        assert!(
            functions
                .iter()
                .any(|f| f["functionName"] == name
                    && f["ranges"][0]["count"].as_u64().unwrap_or(0) > 0),
            "{name} not exercised"
        );
    }
    let used = functions
        .iter()
        .filter(|f| f["ranges"][0]["count"].as_u64().unwrap_or(0) > 0)
        .count();
    eprintln!(
        "Feature viewer runtime function coverage: {used}/{} functions (all seven new graph/state/inspector functions exercised); legacy-view coverage runs separately.",
        functions.len()
    );
}

#[test]
fn exact_feature_screenshots_open_with_alt_caption_and_full_image_on_phone_and_desktop() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let graph_dir = root.join("docs/product/analysis/merge-feature-map");
    let catalog: Value =
        serde_json::from_slice(&std::fs::read(graph_dir.join("feature-screenshots.json")).unwrap())
            .unwrap();
    let ids = [
        "t3:t3-git-changes.inline-review-comments",
        "sym:sym-server.task-diff",
        "pc:ui-client.task-cost-summary",
        "ork:local-agents-core.local-access-modes",
    ];
    for shot in catalog["screenshots"].as_array().unwrap() {
        if !shot["features"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| ids.iter().any(|id| f == id))
        {
            continue;
        }
        let path = graph_dir
            .join(shot["image"].as_str().unwrap())
            .canonicalize()
            .unwrap();
        let route = format!("/{}", path.strip_prefix(&root).unwrap().display());
        let content_type = if route.ends_with(".png") {
            "image/png"
        } else {
            "image/webp"
        };
        site.set_file(&route, std::fs::read(path).unwrap(), content_type);
    }
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url(MAP_ROUTE));
        for id in ids {
            page.eval(&format!("location.hash = 'v=graph&f={id}'"));
            selected(&mut page, id);
            page.until("the mapped picture loaded with its original alt and app caption", "(() => { const figure=document.querySelector('.feature-shots figure'); const img=figure?.querySelector('img'); return img?.complete && img.naturalWidth>0 && img.alt.length>10 && figure.querySelector('figcaption').textContent.includes('·'); })()");
            let original =
                page.eval("document.querySelector('.feature-shots img').getAttribute('src')");
            activate(&mut page, ".feature-shots button");
            page.until("the screenshot opens in an accessible dialog", "document.querySelector('#feature-picture').open && document.querySelector('#feature-picture img').naturalWidth>0 && document.activeElement.textContent==='Close image'");
            assert_eq!(
                page.eval("document.querySelector('#feature-picture a').getAttribute('href')"),
                original
            );
            key(&mut page, "Escape", "Escape", 27);
            page.until("Escape closes the picture and restores the invoking feature figure", "!document.querySelector('#feature-picture').open && document.activeElement.matches('.feature-shots button') && document.querySelector('.det .what') !== null");
        }
        page.eval("location.hash = 'v=graph&f=sym:sym-server.hosted-admission'");
        selected(&mut page, "sym:sym-server.hosted-admission");
        assert_eq!(
            page.eval("document.querySelectorAll('.feature-shots').length"),
            0
        );
    }
}

#[test]
fn graph_pages_keep_real_counts_and_unknown_route_values_do_not_change_the_data_kind() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    page.viewport(1440, 900, false);
    page.open(&site.url(&format!("{MAP_ROUTE}#v=graph&map=links&f={TERMINAL}")));
    selected(&mut page, TERMINAL);
    key(&mut page, "Escape", "Escape", 27);
    let first = page.eval("Array.from(document.querySelectorAll('.graph-node'),n=>n.dataset.id)");
    activate(&mut page, "[data-key='neighborPage:next']");
    assert_ne!(
        page.eval("Array.from(document.querySelectorAll('.graph-node'),n=>n.dataset.id)"),
        first
    );
    assert_eq!(
        page.eval("document.querySelectorAll('.graph-node').length <= 9"),
        true
    );
    assert_eq!(
        page.eval("new URLSearchParams(location.hash.slice(1)).get('neighborPage')"),
        "1"
    );
    page.eval("history.back()");
    page.until("Back restores the first actual neighborhood page",&format!("JSON.stringify(Array.from(document.querySelectorAll('.graph-node'),n=>n.dataset.id)) === JSON.stringify({first})"));
    search(&mut page, "agent");
    let first_results =
        page.eval("Array.from(document.querySelectorAll('.result'),n=>n.dataset.id)");
    activate(&mut page, "[data-key='page:next']");
    assert_ne!(
        page.eval("Array.from(document.querySelectorAll('.result'),n=>n.dataset.id)"),
        first_results
    );
    assert_eq!(page.eval("document.querySelectorAll('.result').length"), 12);
    page.eval(
        "location.hash = 'v=table&what=bogus&sys=unknown&dom=unknown&kind=unknown&f=unknown'",
    );
    page.until("invalid optional table route values retain actual feature records", "document.querySelector('.filters > span')?.textContent.startsWith('1,619 rows') && document.querySelector('select[data-key=\"filter:what\"]').value === 'features' && document.querySelector('.det .what') === null");
}
