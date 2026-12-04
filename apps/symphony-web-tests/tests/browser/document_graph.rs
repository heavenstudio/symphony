//! Open the document graph from the ordinary folder or README reader, follow authored links
//! and return to reading. Every page and graph response comes from this test's loopback site.
use super::{Site, chrome, chrome::Chrome, components::key, site::query, visible};
use serde_json::{Value, json};

const API: &str = "/api/document-graph";
const PRODUCT: &str = "docs/product/README.md";
const READING: &str = "docs/product/DOCUMENT.md";
const CARDS: &str = "docs/product/CARDS.md";
const OPERATIONS: &str = "docs/operations/PUBLISH.md";
const GRAPH: &str = "section[aria-label='Document graph']";
const ENTRY: &str = ".doc-tools a[href$='?view=graph']";
const SEARCH: &str = "input[aria-label='Search documents']";

/// The Product index cites Reading and Cards, which cite one another. Publishing cites
/// Reading from another folder. The ordinary documents and graph describe the same links.
fn graph_site(with_topic_index: bool) -> Site {
    let site = crate::site();
    let pages: [(&str, &str, &[&str]); 4] = [
        (PRODUCT, "Product specs", &[READING, CARDS]),
        (READING, "Reading a document", &[CARDS]),
        (CARDS, "Cards and verdicts", &[READING]),
        (OPERATIONS, "Publishing", &[READING]),
    ];
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    for (path, title, links) in pages {
        nodes.push(json!({"path":path, "title":title}));
        let mut spans = vec![json!({"type":"text", "text":format!("{title}. See ")})];
        for &target in links {
            edges.push(json!({"source":path, "target":target}));
            let (_, name, _) = pages.iter().find(|page| page.0 == target).unwrap();
            spans.push(
                json!({"type":"link","href":format!("/{target}"),"title":"","target":null,
                "spans":[{"type":"text","text":name}]}),
            );
        }
        site.set_document(&json!({
            "version":7,"path":path,"title":title,"waiting":[],"crumbs":[],"headings":[],
            "tasks":[],"cards":[],"threads":{},
            "sections":[{"start":1,"end":2,"key":"intro","hash":"intro","part":0,
                "blocks":[{"type":"paragraph","spans":spans}]}]
        }));
    }
    let mut graph = json!({"nodes":nodes,"edges":edges});
    if with_topic_index {
        // One newer document has no indexed membership. One suggestion crosses folders and
        // has no authored link in either direction.
        graph["topics"] =
            json!([{"id":"review","title":"Review workflow","paths":[READING,CARDS,OPERATIONS]}]);
        graph["similar"] = json!([
            {"source":CARDS,"target":OPERATIONS,"score":0.8},
            {"source":OPERATIONS,"target":CARDS,"score":0.8},
        ]);
    }
    site.set_json(API, &graph);
    site.set_json("/api/folder", &json!({"path":"docs","title":"Documents","crumbs":[],
        "docs":pages.len(),"intro":null,"entries":[
            {"kind":"folder","path":"docs/product","title":"Product","docs":3,"waiting":0,"summary":""},
            {"kind":"folder","path":"docs/operations","title":"Operations","docs":1,"waiting":0,"summary":""}
        ]}));
    site.set_json("/api/asks", &json!({"asks": [], "recipient": null}));
    site.set_json("/api/postponed", &json!([]));
    site
}

fn node(kind: &str, path: &str) -> String {
    format!(".document-graph-node[data-kind='{kind}'][data-path='{path}']")
}

fn listed_titles(page: &mut Chrome, section: &str) -> Value {
    page.eval(&format!(
        "Array.from(document.querySelectorAll(\"[aria-label='{section}'] button\"), b => b.getAttribute('aria-label') ?? b.textContent.trim()).sort()"
    ))
}

fn activate(page: &mut Chrome, selector: &str) {
    page.until(selector, &visible(selector));
    page.eval(&format!("document.querySelector({selector:?}).focus()"));
    key(page, "Enter", "Enter", 13);
}

fn press_graph_button(page: &mut Chrome, label: &str) {
    let button = format!(
        "[...document.querySelectorAll({:?})].find(b => (b.getAttribute('aria-label') ?? b.textContent.trim()) === {label:?})",
        format!("{GRAPH} button")
    );
    page.until(
        label,
        &format!("{button}?.checkVisibility({{visibilityProperty:true}}) === true"),
    );
    page.eval(&format!("{button}.focus()"));
    key(page, "Enter", "Enter", 13);
}

fn open_graph(page: &mut Chrome, site: &Site, route: &str) {
    page.open(&site.url(route));
    page.until("the ordinary reader's Graph link", &visible(ENTRY));
    assert!(
        site.first_asked(API).is_none(),
        "reading requested the graph"
    );
    assert!(!site.asked_ahead().iter().any(|url| url.starts_with(API)));
    activate(page, ENTRY);
    page.until("the document graph", &visible(GRAPH));
    let requests = site.answers(API);
    assert_eq!(requests.len(), 1, "opening the graph reads its collection");
    assert_eq!(
        query(&requests[0].target, "path").as_deref(),
        Some(route.trim_matches('/'))
    );
}

#[test]
fn folder_graph_drills_and_opens_a_document() {
    let Some(mut page) = chrome() else { return };
    let site = graph_site(false);
    page.viewport(1280, 900, false);
    open_graph(&mut page, &site, "/docs/");
    let product = node("folder", "docs/product");
    let operations = node("folder", "docs/operations");
    page.until("both folders are on the overview", &visible(&operations));
    page.until("Product is on the overview", &visible(&product));
    let distance = format!(
        "(() => {{
        const a = document.querySelector({product:?}).getBoundingClientRect();
        const b = document.querySelector({operations:?}).getBoundingClientRect();
        return Math.hypot(a.x + a.width/2 - b.x - b.width/2, a.y + a.height/2 - b.y - b.height/2);
    }})()"
    );
    let before = page.eval(&distance).as_f64().unwrap();
    press_graph_button(&mut page, "Zoom out");
    page.until(
        "zooming out brings the two folders closer",
        &format!("{distance} < {before} - 1"),
    );
    press_graph_button(&mut page, "Fit graph");
    page.until(
        "fitting restores the original scale",
        &format!("Math.abs({distance} - {before}) < 1"),
    );
    activate(&mut page, &product);
    activate(&mut page, &node("document", READING));
    let open = format!("[aria-label='Document details'] a[href='/{READING}']");
    page.until("the ordinary Open document link", &visible(&open));
    assert_eq!(
        page.eval(&format!(
            "document.querySelector({open:?}).textContent.trim().startsWith('Open document')"
        )),
        true
    );
    activate(&mut page, &open);
    let authored = format!(".doc-body a[href='/{CARDS}']");
    page.until("the selected document's authored link", &visible(&authored));
    assert_eq!(
        page.eval("location.pathname + location.search"),
        format!("/{READING}")
    );
    page.eval("history.back()");
    page.until("Back restores the selection in the graph", &visible(&open));
    press_graph_button(&mut page, "Close graph");
    page.until(
        "closing the graph returns to the ordinary folder listing",
        &visible(".folder-entries a[href='/docs/product/']"),
    );
    assert_eq!(page.eval("location.pathname + location.search"), "/docs/");
}

#[test]
fn readme_graph_finds_outbound_links_and_backlinks_on_a_phone() {
    let Some(mut page) = chrome() else { return };
    let site = graph_site(false);
    page.viewport(390, 844, true);
    page.call(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true}),
    );
    open_graph(&mut page, &site, &format!("/{PRODUCT}"));
    page.until(
        "the README opens at its collection overview",
        &visible(&node("document", CARDS)),
    );
    assert_eq!(
        page.eval("document.querySelector('[aria-label=\"Document details\"]') === null"),
        true
    );
    assert_eq!(
        page.eval(&format!(
            "document.querySelector({:?}) === null",
            node("document", OPERATIONS)
        )),
        true
    );
    page.until("the search field", &visible(SEARCH));
    page.eval(&format!(
        "document.querySelector({SEARCH:?}).scrollIntoView({{block:'center'}})"
    ));
    page.tap(SEARCH);
    page.call("Input.insertText", json!({"text":"reading"}));
    let result = "[aria-label='Search results'] button";
    page.until("search finds only the matching page", &format!(
        "document.querySelectorAll({result:?}).length === 1 && document.querySelector({result:?}).textContent.includes('Reading a document')"
    ));
    page.eval(&format!(
        "document.querySelector({result:?}).scrollIntoView({{block:'center'}})"
    ));
    page.tap(result);
    let details = "[aria-label='Document details']";
    page.until("the selected page has document details", &visible(details));
    assert_eq!(
        listed_titles(&mut page, "Links from this document"),
        json!(["Cards and verdicts"])
    );
    assert_eq!(
        listed_titles(&mut page, "Links to this document"),
        json!(["Cards and verdicts", "Product specs", "Publishing"])
    );
    assert_eq!(
        page.eval("document.documentElement.scrollWidth <= innerWidth"),
        true
    );
    press_graph_button(&mut page, "Close graph");
    page.until(
        "the original README can be read again",
        &visible(&format!(".doc-body a[href='/{READING}']")),
    );
    assert_eq!(
        page.eval("location.pathname + location.search"),
        format!("/{PRODUCT}")
    );
}

#[test]
fn partial_topic_index_keeps_new_documents_and_separates_similarity_from_authored_links() {
    let Some(mut page) = chrome() else { return };
    let site = graph_site(true);
    open_graph(&mut page, &site, &format!("/{PRODUCT}"));
    let topic = ".document-graph-node[data-kind='topic'][aria-label='Review workflow']";
    page.until("the index's topic is on the initial map", &visible(topic));
    activate(
        &mut page,
        ".document-graph-node[data-kind='topic'][aria-label='Other documents']",
    );
    page.until(
        "the new, unindexed README is still reachable",
        &visible(&node("document", PRODUCT)),
    );
    press_graph_button(&mut page, "Folders");
    page.until(
        "the folder view retains the Product scope",
        &visible(&node("document", CARDS)),
    );
    press_graph_button(&mut page, "Topics");
    activate(&mut page, topic);
    let cards = node("document", CARDS);
    page.until(
        "the topic opens its matching Product pages",
        &visible(&cards),
    );
    assert_eq!(page.eval("Array.from(document.querySelectorAll('.document-graph-node'), n => n.dataset.path).sort()"), json!([CARDS, READING]));
    activate(&mut page, &cards);
    let suggestion = "[aria-label='Similar documents'] button[aria-label='Publishing']";
    page.until(
        "Cards suggests the page in Operations",
        &visible(suggestion),
    );
    assert_eq!(
        listed_titles(&mut page, "Links from this document"),
        json!(["Reading a document"])
    );
    assert_eq!(
        listed_titles(&mut page, "Links to this document"),
        json!(["Product specs", "Reading a document"])
    );
    activate(&mut page, suggestion);
    page.until(
        "the suggested document opens its own details",
        &visible(&format!(
            "[aria-label='Document details'] a[href='/{OPERATIONS}']"
        )),
    );
}

#[test]
fn reader_backlinks_open_once_and_follow_an_authored_source_in_the_same_checkout() {
    const SUMMARY: &str = "details.document-backlinks > summary";
    let Some(mut page) = chrome() else { return };
    let site = graph_site(true);
    let branch = "/@review~docs";
    page.open(&site.url(&format!("{branch}/{CARDS}")));
    page.until("the reader's backlinks disclosure", &visible(SUMMARY));
    assert_eq!(
        page.eval(&format!("document.querySelector({SUMMARY:?}).textContent")),
        "Links to this document"
    );
    assert_eq!(
        page.eval("document.querySelector('details.document-backlinks').open"),
        false
    );
    assert!(site.first_asked(API).is_none());
    assert!(!site.asked_ahead().iter().any(|url| url.contains(API)));

    activate(&mut page, SUMMARY);
    let source = format!("details.document-backlinks a[href='{branch}/{PRODUCT}']");
    page.until("a source document in this checkout", &visible(&source));
    // Publishing is similar to Cards in both directions, but only Reading and Product link to it.
    assert_eq!(page.eval("Array.from(document.querySelectorAll('details.document-backlinks a'), a => a.pathname).sort()"),
        json!([format!("{branch}/{READING}"), format!("{branch}/{PRODUCT}")]));
    let reads = site.answers(API);
    assert_eq!(reads.len(), 1);
    assert_eq!(
        reads[0].target.split('?').next(),
        Some(format!("{branch}{API}").as_str())
    );
    assert_eq!(query(&reads[0].target, "path").as_deref(), Some(CARDS));

    activate(&mut page, SUMMARY);
    page.until(
        "the backlinks close",
        "document.querySelector('details.document-backlinks')?.open === false",
    );
    activate(&mut page, SUMMARY);
    page.until("the same source reappears when reopened", &visible(&source));
    activate(&mut page, &source);
    page.until("the source document is open in the branch reader", &format!(
        "location.pathname === '{branch}/{PRODUCT}' && document.querySelector('main .doc-head h1')?.textContent === 'Product specs'"
    ));
    assert_eq!(
        site.targets()
            .iter()
            .filter(|url| url.contains(API))
            .count(),
        1,
        "reopening uses the first graph read"
    );
}
