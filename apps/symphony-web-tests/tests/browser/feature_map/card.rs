//! Direct reusable cards use the published inventory, source features and pictures. An
//! individual permalink keeps working in the graph, a native document, and a fresh browser.
use super::super::{chrome, components::key};
use super::sandbox::{frame_activate, frame_eval, frame_until};
use super::{MAP_ROUTE, SCREENS, Site, activate, map_site};
use serde_json::json;
use std::path::Path;

const MEMORY: &str = "ork:memory-reflection.project-memory-panel";
const SOURCE: &str = "sym:board-agents.memory-guard";
const TITLE: &str = "Project memory on the project page";
const STATUS: &str = "No mapped equivalent in Symphony · Recommend adapting";
const IMAGE: &str = "/docs/product/analysis/orkas-evaluation/orkas-project-memory.webp";
const MARKDOWN: &str = r#"[Project memory on the project page](</docs/product/analysis/merge-feature-map/feature-map.html#v=card&f=ork%3Amemory-reflection.project-memory-panel> "symphony-feature")"#;

fn card_site() -> Site {
    let site = map_site();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    site.set_file(
        IMAGE,
        std::fs::read(root.join(&IMAGE[1..])).expect("the published Orkas screenshot"),
        "image/webp",
    );
    site
}

fn native_row(site: &Site, id: &str, title: &str, status: &str) {
    let manifest = "/docs/product/analysis/merge-feature-map/feature-map.cards.json";
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    site.set_file(
        manifest,
        std::fs::read(path.join(&manifest[1..])).unwrap(),
        "application/json",
    );
    site.set_document(&json!({
        "version":1, "path":"docs/FEATURE.md", "title":"Project memory", "waiting":[], "crumbs":[], "headings":[], "tasks":[], "cards":[], "threads":{},
        "sections":[{"start":1,"end":2,"key":"intro","hash":"r1","part":0,"blocks":[{"type":"media","media":{"kind":"feature","src":format!("/docs/product/analysis/merge-feature-map/feature-map.html#v=card&f={id}"),"label":title,"status":status}}]}]
    }));
}

fn rendered(id: &str) -> String {
    format!(
        "document.querySelector('.feature-card-page')?.dataset.featureId === {id:?} && !document.querySelector('.atlas-layout,.graph-layout,.recommendation-main') && !document.querySelector('.top').checkVisibility()"
    )
}

#[test]
fn direct_card_shows_the_review_and_full_size_picture_and_follows_source_history() {
    let Some(mut page) = chrome() else { return };
    let site = card_site();
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url(&format!("{MAP_ROUTE}#v=card&f={MEMORY}")));
        page.until("only the direct feature detail opens", &rendered(MEMORY));
        assert_eq!(
            page.eval("document.querySelector('.det h1').textContent"),
            TITLE
        );
        assert_eq!(
            page.eval("document.querySelector('[data-card-status]').textContent"),
            STATUS
        );
        assert_eq!(page.eval(r#"(() => {
            const id=document.querySelector('.feature-card-page').dataset.featureId;
            const rec=JSON.parse(document.querySelector('#feature-recommendations').textContent).domains.flatMap(d=>d.features).find(r=>r.id===id);
            return document.querySelector('.det .what').textContent===JSON.parse(document.querySelector('#feature-summaries').textContent)[id] &&
                document.querySelector('.recommendation-detail').dataset.decision==='adapt' &&
                document.querySelector('.reason').textContent===rec.rationale &&
                [...document.querySelectorAll('.recommendation-evidence code')].map(e=>e.textContent).join()===rec.evidence.join() &&
                document.documentElement.scrollWidth<=innerWidth;
        })()"#), true);
        activate(&mut page, ".feature-shots [data-image]");
        page.until("the actual 1,440px Orkas screenshot opened", "document.querySelector('#feature-picture').open && document.querySelector('#feature-picture img')?.naturalWidth===1440");
        activate(&mut page, ".picture-scale");
        assert_eq!(
            page.eval(
                "document.querySelector('#feature-picture img').getBoundingClientRect().width"
            ),
            1440
        );
        key(&mut page, "Escape", "Escape", 27);
        page.until("only the picture closes", "document.querySelector('.feature-card-page') && !document.querySelector('#feature-picture').open && document.activeElement.matches('.feature-shots button')");
        activate(&mut page, &format!("[data-source-id='{SOURCE}']"));
        page.until(
            "the reviewed source also opens as one card",
            &rendered(SOURCE),
        );
        assert_eq!(
            page.eval("new URLSearchParams(location.hash.slice(1)).size"),
            2
        );
        page.eval("history.back()");
        page.until("Back restores the Orkas record", &rendered(MEMORY));
        page.eval("history.forward()");
        page.until("Forward restores the source card", &rendered(SOURCE));
        activate(&mut page, "[data-card-close]");
        page.until(
            "a standalone card opens its feature in the real atlas",
            "!!document.querySelector('.atlas-map') && !!document.querySelector('.det .what')",
        );
    }
}

#[test]
fn graph_shares_a_card_independently_of_its_filters_and_missing_ids_get_a_card_fallback() {
    let Some(mut page) = chrome() else { return };
    let site = card_site();
    page.open(&site.url(&format!("{MAP_ROUTE}#v=graph&map=links&f={MEMORY}")));
    page.until(
        "the selected feature exposes a single-record permalink",
        "!!document.querySelector('.det [data-open-card]')",
    );
    let permalink = page.eval("document.querySelector('[data-open-card]').href");
    assert_eq!(permalink,site.url("/docs/product/analysis/merge-feature-map/feature-map.html#v=card&f=ork%3Amemory-reflection.project-memory-panel"));
    page.eval("Object.defineProperty(navigator,'clipboard',{value:{writeText:async text=>{window.lastCopied=text;}}})");
    activate(&mut page, "[data-card-copy=link]");
    page.until(
        "the individual permalink reached the clipboard",
        "document.querySelector('.feature-card-actions [role=status]').textContent==='Link copied'",
    );
    assert_eq!(page.eval("window.lastCopied"), permalink);
    page.eval("navigator.clipboard.writeText=async()=>{throw Error('clipboard denied')}");
    activate(&mut page, "[data-card-copy=markdown]");
    page.until("a denied clipboard selects the exact reusable Markdown", "document.activeElement.matches('.feature-card-actions input[readonly]') && document.activeElement.selectionEnd===document.activeElement.value.length");
    assert_eq!(page.eval("document.activeElement.value"), MARKDOWN);
    activate(&mut page, "[data-open-card]");
    page.until("the shared inspector now stands alone", &rendered(MEMORY));
    activate(&mut page, "[data-card-close]");
    page.until("the graph selection retains its neighborhood view", "document.querySelector('.graph-layout .det [data-open-card]') && new URLSearchParams(location.hash.slice(1)).get('map')==='links'");
    for bad in ["", "missing", "__proto__", "bad%3Cscript%3E"] {
        page.eval(&format!("location.hash='v=card&f={bad}'"));
        page.until("unknown or omitted record is honestly unavailable",&format!("document.querySelector('.feature-card-page h1')?.textContent==='Feature unavailable' && !document.querySelector('.feature-card-page [data-card-copy],.atlas-map') && (document.querySelector('.unavailable-id')?.textContent || '') === decodeURIComponent({bad:?})"));
    }
    page.eval("location.hash='v=card&f=ork%3Aagents-commander.agent-spec'");
    page.until("recorded alternative sources remain individual links",r#"(() => {
        const id=document.querySelector('.feature-card-page')?.dataset.featureId;
        if(id!=='ork:agents-commander.agent-spec') return false;
        const record=JSON.parse(document.querySelector('#feature-recommendations').textContent).domains.flatMap(s=>s.features).find(r=>r.id===id);
        return record.alternatives.length>0 && record.alternatives.every(other=>[...document.querySelectorAll('a[data-source-id]')].some(a=>a.dataset.sourceId===other && new URLSearchParams(a.hash.slice(1)).get('f')===other));
    })()"#);
    page.eval("location.hash='v=card&f=ork%3Aagents-commander.source-priority'");
    page.until("an omitted feature retains its rationale and evidence without an empty source list","document.querySelector('.recommendation-detail')?.dataset.decision==='omit' && !!document.querySelector('.recommendation-evidence code') && ![...document.querySelectorAll('.recommendation-detail h4')].some(h=>h.textContent==='Source features')");
}

#[test]
fn native_markdown_modal_opens_the_real_card_and_escapes_picture_before_dialog() {
    let Some(mut page) = chrome() else { return };
    let site = card_site();
    native_row(&site, MEMORY, TITLE, STATUS);
    page.viewport(390, 844, true);
    page.open(&site.url("/docs/FEATURE.md"));
    activate(&mut page, ".feature-card");
    page.until(
        "the reader opened its native opaque dialog",
        "!!document.querySelector('.feature-dialog:modal iframe[sandbox=\"allow-scripts\"]')",
    );
    frame_until(
        &mut page,
        "the selected Orkas card is the frame's only detail",
        &rendered(MEMORY),
    );
    assert_eq!(
        frame_eval(
            &mut page,
            "document.querySelector('[data-card-status]').textContent"
        ),
        STATUS
    );
    // The native reader owns the only share controls and follows the frame's current record.
    assert_eq!(
        frame_eval(
            &mut page,
            "!!document.querySelector('[data-card-copy], [data-card-close]')"
        ),
        false
    );
    frame_activate(&mut page, &format!("[data-source-id='{SOURCE}']"));
    frame_until(
        &mut page,
        "the linked source opens without mounting a graph",
        &rendered(SOURCE),
    );
    page.until("the native header matches the linked source card", "document.querySelector('.feature-dialog h2').textContent==='Agent memory kept in the repository'");
    page.eval("Object.defineProperty(navigator,'clipboard',{value:{writeText:async text=>{window.lastCopied=text}}});document.querySelector('.feature-dialog-share button').click()");
    page.until(
        "the native toolbar copies the currently displayed card",
        "window.lastCopied?.endsWith('#v=card&f=sym%3Aboard-agents.memory-guard')",
    );
    frame_eval(&mut page, "history.back()");
    frame_until(
        &mut page,
        "Back restores Orkas in its native dialog",
        &rendered(MEMORY),
    );
    page.until(
        "the native header follows Back too",
        &format!("document.querySelector('.feature-dialog h2').textContent==={TITLE:?}"),
    );
    frame_activate(&mut page, ".feature-shots button");
    frame_until(
        &mut page,
        "the native dialog renders the published Orkas screenshot",
        "document.querySelector('#feature-picture').open && document.querySelector('#feature-picture img').naturalWidth===1440",
    );
    key(&mut page, "Escape", "Escape", 27);
    frame_until(
        &mut page,
        "the first Escape returns to the individual card",
        "document.querySelector('.feature-card-page') && !document.querySelector('#feature-picture').open",
    );
    key(&mut page, "Escape", "Escape", 27);
    page.until("the next Escape returns focus to the native closed row","!document.querySelector('.feature-dialog') && document.activeElement.matches('.feature-card')");
}

/// A reusable comparison is its own compact card. A native reader opening one and following
/// an implementation keeps the title, copied address, focus and history on the current card.
#[test]
fn compact_concept_card_opens_fresh_and_follows_source_back_to_the_native_opener() {
    const ID: &str = "f-8f2415ba59be";
    let Some(mut page) = chrome() else { return };
    let site = card_site();
    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/product/analysis/merge-feature-map");
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("feature-map.cards.json")).unwrap())
            .unwrap();
    let title = manifest[ID]["title"]
        .as_str()
        .expect("published comparison title");
    let status = manifest[ID]["status"]
        .as_str()
        .expect("published comparison status");
    page.viewport(1440, 900, false);
    page.open(&site.url(&format!("{MAP_ROUTE}#v=card&f={ID}")));
    page.until(
        "a direct concept link shows only its four-app card",
        &rendered(ID),
    );
    assert_eq!(
        page.eval("document.querySelectorAll('.concept-app').length"),
        4
    );
    assert_eq!(
        page.eval("document.querySelector('.feature-card-page h1').textContent"),
        title
    );
    assert_eq!(
        page.eval("document.querySelector('[data-card-status]').textContent"),
        status
    );
    activate(&mut page, "[data-card-close]");
    page.until("Open feature graph selects the same comparison",&format!("!!document.querySelector('.atlas-map') && document.querySelector('.concept-detail')?.dataset.conceptId==={ID:?}"));

    native_row(&site, ID, title, status);
    page.fresh_context();
    page.viewport(390, 844, true);
    page.open(&site.url("/docs/FEATURE.md"));
    page.until("the reusable comparison starts as a single compact row","!!document.querySelector('.feature-card') && !document.querySelector('iframe,.feature-dialog')");
    activate(&mut page, ".feature-card");
    frame_until(
        &mut page,
        "the named dialog opens the concept's exact four-project comparison",
        &rendered(ID),
    );
    assert_eq!(
        frame_eval(
            &mut page,
            "document.querySelectorAll('.concept-summary button').length"
        ),
        4
    );
    assert_eq!(
        page.eval("document.querySelector('.feature-dialog h2').textContent"),
        title
    );
    let source = frame_eval(
        &mut page,
        "document.querySelector('#concept-app-sym [data-implementation]').dataset.implementation",
    );
    let source = source.as_str().unwrap();
    frame_activate(&mut page, "#concept-app-sym .concept-card-link");
    frame_until(
        &mut page,
        "the underlying source opens in the same dialog",
        &rendered(source),
    );
    let source_title = manifest[source]["title"].as_str().unwrap();
    page.until(
        "the native dialog title follows the implementation",
        &format!("document.querySelector('.feature-dialog h2').textContent==={source_title:?}"),
    );
    frame_eval(&mut page, "history.back()");
    frame_until(
        &mut page,
        "Back restores the concept card and never mounts the atlas",
        &rendered(ID),
    );
    page.until(
        "the native title returns to the comparison",
        &format!("document.querySelector('.feature-dialog h2').textContent==={title:?}"),
    );
    page.eval("Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText:async text=>{window.lastCopied=text;}}});document.querySelector('.feature-dialog-share button').click()");
    page.until(
        "native Copy returns to the focused compact comparison",
        &format!("window.lastCopied?.endsWith('#v=card&f={ID}')===true"),
    );
    frame_activate(&mut page, ".concept-summary button");
    key(&mut page, "Escape", "Escape", 27);
    page.until("Escape restores the closed comparison's own opener","!document.querySelector('.feature-dialog') && document.activeElement.matches('.feature-card')");
}
