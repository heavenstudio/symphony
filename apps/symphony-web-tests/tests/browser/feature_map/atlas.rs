//! Exercise the full inventory, semantic zoom and camera with real browser input.
use super::super::{chrome, chrome::Chrome, components::key};
use super::{MAP_ROUTE, SCREENS, activate, map_site};
use serde_json::{Value, json};

fn ready(page: &mut Chrome) {
    page.until(
        "the full capability atlas",
        "document.querySelectorAll('.atlas-map .star-node').length > 0 && document.querySelectorAll('.atlas-map path[data-similarity]').length > 0",
    );
}

fn group(page: &mut Chrome, key: &str) {
    activate(page, &format!("[data-atlas-key='{key}']"));
}

fn camera(page: &mut Chrome) -> Vec<f64> {
    let value = page.eval(
        "document.querySelector('.atlas-map').getAttribute('viewBox').split(' ').map(Number)",
    );
    serde_json::from_value(value).unwrap()
}

fn moved(page: &mut Chrome, before: &[f64], condition: &str) {
    page.until("camera transformation", &format!("(() => {{ const b=document.querySelector('.atlas-map').viewBox.baseVal; return {condition}; }})()").replace("OLD_W", &before[2].to_string()).replace("OLD_X", &before[0].to_string()));
}

/// One round point represents a feature concept across projects. Threads come from the
/// published semantic index; recorded implementation evidence stays in the comparison.
#[test]
fn fitted_map_uses_every_concept_and_only_real_weighted_similarity_threads() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url(MAP_ROUTE));
        ready(&mut page);
        assert_eq!(page.eval(r#"(() => {
            const index=JSON.parse(document.querySelector('#feature-similarity').textContent);
            const graph=JSON.parse(document.querySelector('#feature-graph').textContent);
            const svg=document.querySelector('.atlas-map'), stage=svg.getBoundingClientRect();
            const source=index.concepts.flatMap(c=>c.features), expected=new Set(graph.nodes.map(n=>n.id));
            const dots=new Set([...svg.querySelectorAll('.star-node')].map(n=>n.dataset.conceptId));
            const edges=new Map(index.links.map(e=>[e.a+'|'+e.b,e.score]));
            const paths=[...svg.querySelectorAll('path[data-similarity]')];
            const labels=[...svg.querySelectorAll('.star-labels text')].map(n=>n.getBoundingClientRect());
            const clear=labels.every((a,i)=>a.left>=stage.left && a.right<=stage.right && a.top>=stage.top &&
                a.bottom<=stage.bottom && labels.slice(i+1).every(b=>a.right<=b.left || b.right<=a.left || a.bottom<=b.top || b.bottom<=a.top));
            return stage.width>=innerWidth-2 && stage.height>innerHeight*.58 &&
                expected.size===1662 && source.length===expected.size && new Set(source).size===expected.size && source.every(id=>expected.has(id)) &&
                index.concepts.length===dots.size && index.concepts.every(c=>dots.has(c.id)) &&
                svg.querySelectorAll('.star-core').length===dots.size && !svg.querySelector('rect,[data-atlas-kind=app]') &&
                paths.length===edges.size && paths.every(p=>Number(p.dataset.score)===edges.get(p.dataset.a+'|'+p.dataset.b)) &&
                labels.length>=3 && clear && !document.querySelector('.det');
        })()"#),true,"one node per concept and non-overlapping overview labels at {width}×{height}");
        let first = camera(&mut page);
        activate(&mut page, ".star-cluster-label");
        moved(&mut page, &first, "b.width < OLD_W*.8");
        page.until("zoom reveals a legible number of feature names","document.querySelectorAll('.star-feature-label').length>0 && document.querySelectorAll('.star-feature-label').length<=48");
        activate(&mut page, "[data-camera=fit]");
        moved(&mut page, &first, "Math.abs(b.width-OLD_W)<.1");
        activate(&mut page, "[data-camera=expand]");
        page.until("expanded constellation fills the viewport","document.querySelector('[data-camera=expand]').getAttribute('aria-pressed')==='true' && document.querySelector('.atlas-map').clientHeight>innerHeight*.76");
        activate(&mut page, "[data-camera=expand]");
        activate(&mut page, "[data-key='mode:missing']");
        assert_eq!(page.eval(r#"(() => {
            const g=JSON.parse(document.querySelector('#feature-graph').textContent);
            const i=JSON.parse(document.querySelector('#feature-similarity').textContent);
            const counterparts=new Set(g.edges.filter(e=>e.r!=='depends').flatMap(e=>e.a.startsWith('sym:')?[e.b]:e.b.startsWith('sym:')?[e.a]:[]));
            const missing=new Set(g.nodes.filter(n=>n.s!=='sym' && n.k!=='m' && !counterparts.has(n.id)).map(n=>n.id));
            const wanted=i.concepts.filter(c=>c.features.some(id=>missing.has(id)));
            const shown=new Set([...document.querySelectorAll('.star-node')].map(n=>n.dataset.conceptId));
            return shown.size===wanted.length && wanted.every(c=>shown.has(c.id));
        })()"#),true);
    }
}

#[test]
fn concept_selection_compares_all_four_apps_and_shares_reviewed_sources_and_neighbors() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    let image = "/docs/product/analysis/orkas-evaluation/orkas-project-memory.webp";
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    site.set_file(
        image,
        std::fs::read(root.join(&image[1..])).unwrap(),
        "image/webp",
    );
    let memory = "ork:memory-reflection.project-memory-panel";
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url(MAP_ROUTE));
        ready(&mut page);
        let id=page.eval(&format!("JSON.parse(document.querySelector('#feature-similarity').textContent).concepts.find(c=>c.features.includes({memory:?})).id"));
        let id = id.as_str().unwrap();
        group(&mut page, id);
        page.until("the selected concept opens four distinct app comparisons",&format!("document.querySelector('.concept-detail')?.dataset.conceptId==={id:?} && document.querySelectorAll('.concept-app').length===4 && new URLSearchParams(location.hash.slice(1)).get('c')==={id:?}"));
        assert_eq!(page.eval(&format!(r#"(() => {{
            const c=JSON.parse(document.querySelector('#feature-similarity').textContent).concepts.find(c=>c.id==={id:?});
            const panel=document.querySelector('.concept-detail');
            const records=[...panel.querySelectorAll('[data-implementation]')];
            return ['sym','t3','ork','pc'].every(s=>panel.querySelector('[data-comparison-system="'+s+'"]')) &&
                c.features.length===records.length && records.every(r=>c.features.includes(r.dataset.implementation) && r.dataset.implementation.startsWith(r.closest('[data-comparison-system]').dataset.comparisonSystem+':')) &&
                panel.querySelector('[data-implementation="{memory}"] .decision-badge').textContent==='Recommend adapting' &&
                panel.querySelector('[data-implementation="{memory}"] .concept-evidence code').textContent.length>0 &&
                new URLSearchParams(panel.querySelector('[data-implementation="{memory}"] .concept-card-link').hash.slice(1)).get('f')==={memory:?};
        }})()"#)),true);
        activate(&mut page, ".concept-detail .feature-shots button");
        page.until("its actual image enlarges","document.querySelector('#feature-picture').open && document.querySelector('#feature-picture img').naturalWidth===1440");
        key(&mut page, "Escape", "Escape", 27);
        activate(&mut page, ".concept-neighbors [data-neighbor-concept]");
        page.until("a semantic neighbor is another four-app comparison",&format!("document.querySelector('.concept-detail')?.dataset.conceptId!=={id:?} && document.querySelectorAll('.concept-app').length===4"));
        page.eval("history.back()");
        page.until(
            "Back restores the exact concept",
            &format!("document.querySelector('.concept-detail')?.dataset.conceptId==={id:?}"),
        );
        let share = page.eval("document.querySelector('#graph-link').value");
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(share.as_str().unwrap());
        page.until(
            "a copied concept link opens the same comparison in a fresh browser",
            &format!("document.querySelector('.concept-detail')?.dataset.conceptId==={id:?}"),
        );
        page.eval(&format!("location.hash='v=graph&f={memory}'"));
        page.until("existing source links retain the exact individual record","document.querySelector('.det h3')?.textContent==='Project memory on the project page' && !!document.querySelector('[data-compare-concept]')");
        activate(&mut page, "[data-compare-concept]");
        page.until(
            "the exact record can also be compared across apps",
            &format!("document.querySelector('.concept-detail')?.dataset.conceptId==={id:?}"),
        );
    }
}

/// A real pointer reaches a feature point before it has a label. Search then locates the
/// recorded three-project worktree concept, including the fourth project's partial comparison.
#[test]
fn pressing_a_round_point_and_searching_comparisons_work_on_desktop_and_phone() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    let worktree = "f-8f2415ba59be";
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url(MAP_ROUTE));
        ready(&mut page);
        let point=page.eval(r#"(() => {
            for(const e of document.querySelectorAll('.star-node')){
                const b=e.getBoundingClientRect(),x=b.x+b.width/2,y=b.y+b.height/2;
                if(document.elementFromPoint(x,y)?.closest('.star-node')===e) return [e.dataset.conceptId,x,y];
            }
            return [];
        })()"#);
        let clicked = point[0].as_str().expect("a directly clickable concept");
        if phone {
            page.call(
                "Emulation.setTouchEmulationEnabled",
                json!({"enabled":true}),
            );
            page.tap(&format!(".star-node[data-concept-id='{clicked}']"));
        } else {
            for (kind, buttons) in [("mousePressed", 1), ("mouseReleased", 0)] {
                pointer(
                    &mut page,
                    kind,
                    point[1].as_f64().unwrap(),
                    point[2].as_f64().unwrap(),
                    buttons,
                );
            }
        }
        page.until(
            "real mouse or finger selected the same point",
            &format!("document.querySelector('.concept-detail')?.dataset.conceptId==={clicked:?}"),
        );
        activate(&mut page, ".concept-detail .close");
        page.eval("const search=document.querySelector('#q');search.value='Isolate concurrent work in Git worktrees';search.dispatchEvent(new Event('input'))");
        page.until("the conceptual title is searchable",&format!("document.querySelector('.atlas-results[open] [data-result-concept={worktree:?}]')?.checkVisibility()===true"));
        activate(&mut page, &format!("[data-result-concept='{worktree}']"));
        page.until("the three recorded implementations and fourth comparison are distinguishable at a glance",r#"(() => {
            const rows=[...document.querySelectorAll('.concept-summary button')];
            return rows.length===4 && rows.every(b=>b.getBoundingClientRect().top>=0 && b.getBoundingClientRect().bottom<=innerHeight) &&
                rows.every(b=>b.dataset.summarySystem==='ork'?b.textContent.includes('Partial match'):b.textContent.includes('Recorded equivalent')) &&
                document.querySelectorAll('.concept-detail [data-implementation]').length===3;
        })()"#);
        page.eval("Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText:async text=>{window.lastCopied=text;}}})");
        activate(&mut page, "[data-concept-copy=link]");
        page.until(
            "Copy links straight to the comparison",
            &format!("window.lastCopied?.endsWith('#v=graph&c={worktree}')===true"),
        );
        page.eval("navigator.clipboard.writeText=async()=>{throw Error('clipboard restricted')}");
        activate(&mut page, "[data-concept-copy=markdown]");
        let markdown = format!(
            r#"[Isolate concurrent work in Git worktrees](</docs/product/analysis/merge-feature-map/feature-map.html#v=card&f={worktree}> "symphony-feature")"#
        );
        page.until("denied clipboard exposes a native interactive comparison directive",&format!("document.activeElement.matches('.concept-detail input[readonly]') && document.activeElement.value==={markdown:?}"));
        activate(&mut page, "[data-summary-system=ork]");
        assert_eq!(
            page.eval("document.activeElement.matches('#concept-app-ork h3')"),
            true
        );
        activate(&mut page, "#concept-app-ork .concept-relations summary");
        assert_eq!(page.eval("document.querySelector('#concept-app-ork .concept-relations a')?.getAttribute('href').includes('#v=card&f=')"),true);
        activate(&mut page, ".concept-detail .close");
        for system in ["sym", "t3", "pc"] {
            activate(&mut page, &format!("[data-key='app:{system}']"));
        }
        page.until("an app-only filter cannot include a concept with no source in that app","!document.querySelector('.star-node') && document.querySelector('.atlas-empty')?.textContent==='No matching features.'");
        page.eval("location.hash='v=graph&f=sym%3Aboard-agents.worktree-per-task'");
        page.until(
            "a non-representative worktree implementation opens its own source detail",
            "document.querySelector('.det h3')?.textContent==='A worktree per launched agent'",
        );
        // An opaque report frame uses fragment navigation when pushState is unavailable.
        // Wait for that hashchange so a second render cannot silently discard restored focus.
        page.eval("history.pushState=()=>{throw new DOMException('Opaque origin','SecurityError')};addEventListener('hashchange',()=>window.escapeHashSettled=true,{once:true})");
        key(&mut page, "Escape", "Escape", 27);
        page.until(
            "after fragment navigation, closing a source keeps focus on its shared feature point",
            &format!("window.escapeHashSettled && document.activeElement.matches('.star-node[data-concept-id={worktree:?}]')"),
        );
        page.eval("location.hash='v=graph&c=f-fd22ae2e7972'");
        page.until("a reviewed variant explains its actual differences using the accepted comparison",r#"(() => {
            const c=JSON.parse(document.querySelector('#feature-similarity').textContent).concepts.find(c=>c.id==='f-fd22ae2e7972');
            return c.comparison?.length>0 && document.querySelector('.concept-basis')?.textContent===c.comparison;
        })()"#);
    }
}

fn pointer(page: &mut Chrome, kind: &str, x: f64, y: f64, buttons: u32) {
    page.call(
        "Input.dispatchMouseEvent",
        json!({"type": kind, "x":x, "y":y, "button":"left", "buttons":buttons,"clickCount":1}),
    );
}

#[test]
fn wheel_drag_keyboard_and_pinch_move_the_same_vector_camera() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    page.viewport(1440, 900, false);
    page.open(&site.url(MAP_ROUTE));
    ready(&mut page);
    let before = camera(&mut page);
    let world = "(() => { const s=document.querySelector('.atlas-map'); const p=new DOMPoint(390,460).matrixTransform(s.getScreenCTM().inverse()); return [p.x,p.y]; })()";
    let anchor: Vec<f64> = serde_json::from_value(page.eval(world)).unwrap();
    page.call(
        "Input.dispatchMouseEvent",
        json!({"type":"mouseWheel","x":390,"y":460,"deltaX":0,"deltaY":-200}),
    );
    moved(&mut page, &before, "b.width < OLD_W");
    let after: Vec<f64> = serde_json::from_value(page.eval(world)).unwrap();
    assert!((after[0] - anchor[0]).abs() < 0.1 && (after[1] - anchor[1]).abs() < 0.1);
    let before_drag = camera(&mut page);
    pointer(&mut page, "mousePressed", 390., 460., 1);
    pointer(&mut page, "mouseMoved", 455., 485., 1);
    pointer(&mut page, "mouseReleased", 455., 485., 0);
    moved(&mut page, &before_drag, "b.x < OLD_X");
    assert_eq!(page.eval("document.querySelector('.det') === null"), true);
    page.eval("document.querySelector('.atlas-map').focus()");
    key(&mut page, "Home", "Home", 36);
    moved(&mut page, &before, "Math.abs(b.width-OLD_W)<.1");
    let reset = camera(&mut page);
    key(&mut page, "ArrowRight", "ArrowRight", 39);
    moved(&mut page, &reset, "b.x > OLD_X");
    page.viewport(390, 844, true);
    page.open(&site.url(MAP_ROUTE));
    ready(&mut page);
    let phone_before = camera(&mut page);
    let touch = |x, y, id| json!({"x":x,"y":y,"id":id,"radiusX":3,"radiusY":3});
    for (kind, points) in [
        (
            "touchStart",
            json!([touch(125, 475, 1), touch(245, 475, 2)]),
        ),
        ("touchMove", json!([touch(85, 475, 1), touch(285, 475, 2)])),
        ("touchEnd", Value::Array(Vec::new())),
    ] {
        page.call(
            "Input.dispatchTouchEvent",
            json!({"type":kind,"touchPoints":points}),
        );
    }
    moved(&mut page, &phone_before, "b.width < OLD_W*.8");
}
