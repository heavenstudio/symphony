//! Exercise the full inventory, semantic zoom and camera with real browser input.
use super::super::{chrome, chrome::Chrome, components::key};
use super::{MAP_ROUTE, SCREENS, activate, map_site};
use serde_json::{Value, json};

fn ready(page: &mut Chrome) {
    page.until(
        "the full capability atlas",
        "document.querySelector('.atlas-map')?.dataset.level==='regions' && document.querySelectorAll('.atlas-map [data-region-id]').length===11",
    );
}

fn drill_to_topic(page: &mut Chrome, id: &str) {
    let keys=page.eval(&format!("(()=>{{const i=JSON.parse(document.querySelector('#feature-similarity').textContent), topic=i.clusters.find(t=>t.id===i.concepts.find(c=>c.id==={id:?}).cluster);return [topic.region,topic.id]}})()"));
    let region = keys[0].as_str().unwrap();
    let topic = keys[1].as_str().unwrap();
    activate(page, &format!(".star-group[data-region-id='{region}']"));
    page.until("the selected neighborhood reveals its own topics",&format!("document.querySelector('.atlas-map:not([data-flying])')?.dataset.level==='topics' && document.querySelector('[data-cluster-id={topic:?}]')?.checkVisibility()"));
    activate(page, &format!(".star-group[data-cluster-id='{topic}']"));
    page.until("the selected topic reveals individual comparisons",&format!("document.querySelector('.atlas-map:not([data-flying])')?.dataset.level==='features' && document.querySelector('.star-node[data-concept-id={id:?}]')?.checkVisibility()"));
}

fn group(page: &mut Chrome, key: &str) {
    drill_to_topic(page, key);
    activate(page, &format!(".star-node[data-concept-id='{key}']"));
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

/// Scope is the visible geometric centers, independent of the renderer's overscan cache.
fn assert_visible_scope(page: &mut Chrome, unit: (&str, &str)) -> (u64, u64) {
    let scope = page.eval(r#"(()=>{
        const svg=document.querySelector('.atlas-map'),box=svg.viewBox.baseVal;
        const marks=[...svg.querySelectorAll('.star-points > [data-atlas-key]')];
        const visible=marks.filter(n=>{const m=n.transform.baseVal[0].matrix;
            return m.e>=box.x&&m.e<=box.x+box.width&&m.f>=box.y&&m.f<=box.y+box.height;});
        return [visible.length,marks.length,document.querySelector('.atlas-camera-caption').textContent];
    })()"#);
    let count = scope[0].as_u64().unwrap();
    let named = if count == 1 { unit.0 } else { unit.1 };
    assert!(
        scope[2]
            .as_str()
            .unwrap()
            .starts_with(&format!("{count} {named} visible · ")),
        "{scope}"
    );
    (count, scope[1].as_u64().unwrap())
}

/// Every record is represented at fit by its region's count. Only viewport-near topics
/// or individual points are mounted at their respective zoom levels.
#[test]
fn sparse_levels_preserve_group_counts_exact_scores_history_and_visible_density() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url(MAP_ROUTE));
        ready(&mut page);
        assert_eq!(
            assert_visible_scope(&mut page, ("neighborhood", "neighborhoods")).0,
            11
        );
        assert_eq!(page.eval(r#"(()=>{
            const i=JSON.parse(document.querySelector('#feature-similarity').textContent), svg=document.querySelector('.atlas-map'), stage=svg.getBoundingClientRect();
            const g=JSON.parse(document.querySelector('#feature-graph').textContent), records=i.concepts.flatMap(c=>c.features), all=new Set(g.nodes.map(n=>n.id));
            const rows=[...svg.querySelectorAll('[data-region-id]')],counts=new Map(i.regions.map(r=>[r.id,r.count]));
            const group=new Map(i.clusters.map(t=>[t.id,t.region])), region=new Map(i.concepts.map(c=>[c.id,group.get(c.cluster)]));
            const pairs=new Map();for(const e of i.links){const a=region.get(e.a),b=region.get(e.b);const k=[a,b].sort().join('|');if(a!==b){const r=pairs.get(k)||[0,0];r[0]++;r[1]=Math.max(r[1],e.score);pairs.set(k,r);}}
            const links=[...svg.querySelectorAll('[data-group-thread]')], labels=[...svg.querySelectorAll('.star-labels text')].map(x=>x.getBoundingClientRect());
            const clear=labels.every((a,j)=>a.x>=stage.x && a.right<=stage.right && a.y>=stage.y && a.bottom<=stage.bottom && labels.slice(j+1).every(b=>a.x>=b.right||a.right<=b.x||a.y>=b.bottom||a.bottom<=b.y));
            return stage.width>=innerWidth-2 && stage.height>innerHeight*.58 && records.length===all.size && new Set(records).size===all.size && records.every(id=>all.has(id)) &&
              rows.length===11 && rows.every(n=>counts.get(n.dataset.regionId)===Number(n.dataset.count)) && rows.reduce((n,r)=>n+Number(r.dataset.count),0)===i.concepts.length &&
              !svg.querySelector('.star-node,[data-cluster-id],[data-similarity]') && svg.querySelectorAll('*').length<200 &&
              labels.length===rows.length && clear && links.length>0 && links.every(l=>{const p=pairs.get([l.dataset.a,l.dataset.b].sort().join('|'));return p&&p[0]===Number(l.dataset.count)&&p[1]===Number(l.dataset.score);});
        })()"#),true,"truthful, legible and sparse initial overview at {width}×{height}");
        let first = camera(&mut page);
        drill_to_topic(&mut page, "f-8f2415ba59be");
        moved(&mut page, &first, "b.width<OLD_W*.2");
        let (visible, mounted) =
            assert_visible_scope(&mut page, ("feature concept", "feature concepts"));
        assert!(
            mounted > visible,
            "the caption excludes real overscan points"
        );
        assert_eq!(page.eval(r#"(()=>{
            const i=JSON.parse(document.querySelector('#feature-similarity').textContent), edges=new Map(i.links.map(e=>[[e.a,e.b].sort().join('|'),e.score]));
            const svg=document.querySelector('.atlas-map'),box=svg.viewBox.baseVal;
            const points=[...svg.querySelectorAll('.star-node')], paths=[...svg.querySelectorAll('[data-similarity]')], ids=new Set(points.map(p=>p.dataset.conceptId));
            return points.length>1 && points.length<=180 && points.length<i.concepts.length/4 &&
                points.every(p=>{const m=p.transform.baseVal[0].matrix;return m.e>=box.x-.4*box.width&&m.e<=box.x+1.4*box.width&&m.f>=box.y-.4*box.height&&m.f<=box.y+1.4*box.height;}) &&
                paths.length>0&&paths.length<=240&&paths.every(p=>ids.has(p.dataset.a)&&ids.has(p.dataset.b)&&Number(p.dataset.score)===edges.get([p.dataset.a,p.dataset.b].sort().join('|'))) &&
                !svg.querySelector('[data-region-id],[data-cluster-id],[data-group-thread]') && svg.querySelector('.star-feature-label');
        })() ? true : false"#),true);
        assert_eq!(page.eval(r#"(()=>{
            const svg=document.querySelector('.atlas-map'),stage=svg.getBoundingClientRect();
            const seen=[...svg.querySelectorAll('.star-node')].flatMap(n=>{const r=n.querySelector('.star-core').getBoundingClientRect(),x=r.x+r.width/2,y=r.y+r.height/2;
                if(x<stage.left||x>stage.right||y<stage.top||y>stage.bottom) return [];
                const hit=document.elementFromPoint(x,y);return hit?.closest('.atlas-camera,.constellation-key,.atlas-status')?[]:[{n,hit}];
            });
            return seen.length>3 && seen.every(({n,hit})=>hit?.closest('.star-node')===n);
        })()"#),true,"every visible feature marker wins at its center above neighboring labels");
        page.eval("history.back()");
        page.until("Back restores the region's topic level","document.querySelector('.atlas-map')?.dataset.level==='topics' && document.querySelectorAll('[data-cluster-id]').length>0 && !document.querySelector('.star-node')");
        assert_visible_scope(&mut page, ("topic", "topics"));
        page.eval("history.back()");
        ready(&mut page);
        activate(&mut page, "[data-camera=expand]");
        page.until("expanded constellation fills its viewport","document.querySelector('[data-camera=expand]').getAttribute('aria-pressed')==='true' && document.querySelector('.atlas-map').clientHeight>innerHeight*.76");
        activate(&mut page, "[data-camera=expand]");
        activate(&mut page, "[data-key='mode:missing']");
        assert_visible_scope(&mut page, ("neighborhood", "neighborhoods"));
        assert_eq!(page.eval(r#"(()=>{
            const g=JSON.parse(document.querySelector('#feature-graph').textContent),i=JSON.parse(document.querySelector('#feature-similarity').textContent);
            const counterparts=new Set(g.edges.filter(e=>e.r!=='depends').flatMap(e=>e.a.startsWith('sym:')?[e.b]:e.b.startsWith('sym:')?[e.a]:[]));
            const missing=new Set(g.nodes.filter(n=>n.s!=='sym'&&n.k!=='m'&&!counterparts.has(n.id)).map(n=>n.id));
            const region=new Map(i.clusters.map(t=>[t.id,t.region])), expected=new Map();for(const c of i.concepts)if(c.features.some(id=>missing.has(id))){const r=region.get(c.cluster);expected.set(r,(expected.get(r)||0)+1);}
            const shown=[...document.querySelectorAll('[data-region-id]')];return expected.size===shown.length&&shown.every(r=>expected.get(r.dataset.regionId)===Number(r.dataset.count));
        })()"#),true);
        page.eval("location.hash='v=graph&q=sym%3Aboard-agents.worktree-per-task'");
        page.until("an exact source search shows one feature concept", "document.querySelector('.atlas-map')?.dataset.level==='features' && document.querySelectorAll('.star-node').length===1");
        assert_eq!(
            assert_visible_scope(&mut page, ("feature concept", "feature concepts")).0,
            1
        );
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
        drill_to_topic(&mut page, worktree);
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
        page.eval(&format!("document.querySelector('#q').value={worktree:?};document.querySelector('#q').dispatchEvent(new Event('input'))"));
        page.until("an exact concept ID centers its own searchable feature without opening it", &format!(r#"(()=>{{
            const svg=document.querySelector('.atlas-map'),point=svg?.querySelector('.star-node[data-concept-id={worktree:?}] .star-core');
            if(!point || svg.dataset.level!=='features')return false;
            const p=point.getBoundingClientRect(),r=svg.getBoundingClientRect();
            return !document.querySelector('.det') && svg.querySelectorAll('.star-node').length===1 &&
                p.x>=r.left && p.right<=r.right && p.y>=r.top && p.bottom<=r.bottom;
        }})()"#));
    }
}

/// Buffered points support smooth panning, and some names are deliberately omitted from a
/// dense view. Enumerate the actual keyboard sequence against the positions visible to a reader.
#[test]
fn tab_reaches_every_visible_point_and_returns_to_unlabeled_features() {
    use std::collections::BTreeSet;
    const DEFAULT_LANDING: &str = "f-07c38a8f6b62";
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    for (width, height, phone) in SCREENS {
        for use_default_landing in [false, true] {
            page.fresh_context();
            page.viewport(width, height, phone);
            page.open(&site.url(&format!("{MAP_ROUTE}#v=graph&g=topic-27")));
            page.until("the worktree topic shows its feature markers","document.querySelector('.atlas-map')?.dataset.level==='features' && !!document.querySelector('.star-node')");
            let expected:Vec<String>=serde_json::from_value(page.eval(r#"(()=>{
                const svg=document.querySelector('.atlas-map'),box=svg.getBoundingClientRect();
                return [...svg.querySelectorAll('.star-node')].filter(n=>{const b=n.querySelector('.star-core').getBoundingClientRect();
                    const x=b.x+b.width/2,y=b.y+b.height/2;return x>=box.left&&x<=box.right&&y>=box.top&&y<=box.bottom;
                }).map(n=>n.dataset.conceptId);
            })()"#)).unwrap();
            let hidden_label=page.eval(r#"[...document.querySelectorAll('.star-node[tabindex="0"]')].find(n=>!document.querySelector('[data-label-concept="'+n.dataset.conceptId+'"]')).dataset.conceptId"#);
            let target = if use_default_landing {
                DEFAULT_LANDING
            } else {
                hidden_label.as_str().unwrap()
            };
            assert!(expected.len() > 20 && expected.iter().any(|id| id == target));
            assert_eq!(
                page.eval("document.querySelector('.star-labels [tabindex]')===null"),
                true,
                "a feature has a single keyboard target regardless of whether its name is drawn"
            );
            let mut reached = Vec::new();
            page.eval("document.querySelector('.atlas-map').focus()");
            for _ in &expected {
                key(&mut page, "Tab", "Tab", 9);
                let focused = page.eval("document.activeElement.dataset.conceptId");
                reached.push(
                    focused
                        .as_str()
                        .expect("Tab lands on an individual feature")
                        .to_owned(),
                );
            }
            assert_eq!(
                reached.iter().collect::<BTreeSet<_>>(),
                expected.iter().collect::<BTreeSet<_>>(),
                "Tab must enumerate every geometric center once at {width}×{height}"
            );
            assert_eq!(reached.len(), reached.iter().collect::<BTreeSet<_>>().len());
            let n = reached.iter().position(|id| id == target).unwrap();
            page.eval("document.querySelector('.atlas-map').focus()");
            for _ in 0..=n {
                key(&mut page, "Tab", "Tab", 9);
            }
            if n > 0 {
                for event in ["keyDown", "keyUp"] {
                    page.call("Input.dispatchKeyEvent",json!({"type":event,"key":"Tab","code":"Tab","windowsVirtualKeyCode":9,"modifiers":8}));
                }
                assert_eq!(
                    page.eval("document.activeElement.dataset.conceptId"),
                    reached[n - 1]
                );
                key(&mut page, "Tab", "Tab", 9);
            }
            assert_eq!(page.eval("const n=document.querySelector('.atlas-focus-name');!n.hidden&&n.textContent===document.activeElement.querySelector('title').textContent"),true);
            if use_default_landing {
                key(&mut page, " ", "Space", 32);
            } else {
                key(&mut page, "Enter", "Enter", 13);
            }
            page.until("the keyboard opens the focused feature’s four-app comparison",&format!("document.querySelector('.concept-detail')?.dataset.conceptId==={target:?} && document.querySelectorAll('.concept-app').length===4"));
            key(&mut page, "Escape", "Escape", 27);
            page.until("closing the comparison restores the same dot and its readable focus name",&format!("document.activeElement.dataset.conceptId==={target:?} && !document.querySelector('.atlas-focus-name').hidden"));
        }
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
    let fitted = camera(&mut page);
    page.eval("window.fitPoint=document.querySelector('[data-region-id]');window.fitMutations=0;window.panObserver=new MutationObserver(entries=>window.fitMutations+=entries.reduce((n,e)=>n+e.addedNodes.length+e.removedNodes.length,0));window.panObserver.observe(document.querySelector('.atlas-map'),{subtree:true,childList:true})");
    pointer(&mut page, "mousePressed", 390., 460., 1);
    pointer(&mut page, "mouseMoved", 404., 460., 1);
    pointer(&mut page, "mouseReleased", 404., 460., 0);
    moved(&mut page, &fitted, "b.x<OLD_X");
    assert_eq!(page.eval("window.panObserver.disconnect();window.fitPoint===document.querySelector('[data-region-id]') && window.fitMutations===0"),true,"panning inside the camera buffer must preserve SVG elements without recreating nodes, labels or links");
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
    key(&mut page, "Home", "Home", 36);
    page.until(
        "Fit returns the map to its initial neighborhood level",
        "document.querySelector('.atlas-map:not([data-flying])')?.dataset.level==='regions'",
    );
    let location=page.eval("(()=>{const r=document.querySelector('[data-region-id=region-git] .group-core').getBoundingClientRect();return [r.x+r.width/2,r.y+r.height/2]})()");
    for (delta, next) in [(-330, "topics"), (-390, "features")] {
        page.call(
            "Input.dispatchMouseEvent",
            json!({"type":"mouseWheel","x":location[0],"y":location[1],"deltaX":0,"deltaY":delta}),
        );
        page.until("focal wheel zoom changes the level and culls the previous one",&format!("document.querySelector('.atlas-map').dataset.level==={next:?} && !document.querySelector('[data-region-id]')"));
    }
    key(&mut page, "Home", "Home", 36);
    ready(&mut page);
    page.viewport(390, 844, true);
    page.open(&site.url(MAP_ROUTE));
    ready(&mut page);
    let phone_before = camera(&mut page);
    let touch = |x, y, id| json!({"x":x,"y":y,"id":id,"radiusX":3,"radiusY":3});
    for (spread, next) in [(120, "topics"), (105, "features")] {
        for (kind, points) in [
            (
                "touchStart",
                json!([touch(145, 475, 1), touch(225, 475, 2)]),
            ),
            (
                "touchMove",
                json!([touch(185 - spread, 475, 1), touch(185 + spread, 475, 2)]),
            ),
            ("touchEnd", Value::Array(Vec::new())),
        ] {
            page.call(
                "Input.dispatchTouchEvent",
                json!({"type":kind,"touchPoints":points}),
            );
        }
        page.until(
            "a two-finger pinch changes semantic levels without using a group button",
            &format!("document.querySelector('.atlas-map').dataset.level==={next:?}"),
        );
    }
    moved(&mut page, &phone_before, "b.width < OLD_W*.2");
}
