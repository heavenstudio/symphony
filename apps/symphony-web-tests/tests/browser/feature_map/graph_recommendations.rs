//! Graph decisions intersect app and coverage predicates on one source record. Deliberate
//! fixture verdicts expose mixed-concept counterexamples without changing the published study.
use super::super::{chrome, components::key};
use super::{MAP_ROUTE, SCREENS, Site, activate, map_site};
use serde_json::{Value, json};

const SYM: &str = "sym:board-agents.worktree-per-task";
const T3: &str = "t3:t3-git-changes.worktree-per-thread";
const PC: &str = "pc:workspaces-git.per-task-worktree";
const MANUAL: &str = "ork:agents-commander.agent-create-manual";
const CREATE: &str = "pc:agents-org.create-by-person";
const QUALITY: &str = "ork:agents-commander.spec-quality-gate";
const NOTICE: &str = "t3:t3-web-shell.thread-notifications";
const SELECT: &str = "select[data-key='graph:recommendation']";
const FIXTURE: [(&str, &str); 7] = [
    (SYM, "keep"),
    (T3, "adopt"),
    (PC, "omit"),
    (MANUAL, "omit"),
    (CREATE, "adopt"),
    (QUALITY, "adapt"),
    (NOTICE, "defer"),
];

fn payload(html: &str, id: &str) -> (usize, usize) {
    let marker = format!("<script type=\"application/json\" id=\"{id}\">");
    let start = html.find(&marker).unwrap() + marker.len();
    (start, start + html[start..].find("</script>").unwrap())
}

fn fixture() -> Site {
    let site = map_site();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/product/analysis/merge-feature-map");
    let mut html = std::fs::read_to_string(root.join("feature-map.html")).unwrap();
    let graph: Value =
        serde_json::from_slice(&std::fs::read(root.join("feature-graph.json")).unwrap()).unwrap();
    let (start, end) = payload(&html, "feature-cards");
    let mut cards: Value = serde_json::from_str(&html[start..end]).unwrap();
    let mut studies = serde_json::Map::new();
    for node in graph["nodes"].as_array().unwrap() {
        let id = node["id"].as_str().unwrap();
        let verdict = FIXTURE
            .iter()
            .find(|(chosen, _)| *chosen == id)
            .map(|(_, decision)| *decision);
        let action = match verdict {
            Some("keep") => "Recommend keeping",
            Some("adopt") => "Recommend adopting",
            Some("adapt") => "Recommend adapting",
            Some("defer") => "Recommend deferring",
            Some("omit") => "Recommend omitting",
            _ => "Review pending",
        };
        let standing = cards[id]["status"]
            .as_str()
            .unwrap()
            .split(" · ")
            .next()
            .unwrap();
        cards[id]["status"] = json!(format!("{standing} · {action}"));
        if let Some(decision) = verdict {
            let domain = node["d"].as_str().unwrap();
            let study = studies.entry(domain.to_owned()).or_insert_with(|| {
                json!({
                    "domain":domain, "synthesis":"Fixture for graph filtering.", "features":[]
                })
            });
            study["features"].as_array_mut().unwrap().push(json!({
                "id":id, "decision":decision, "rationale":format!("Fixture decision for {id}."),
                "source":[id], "evidence":["Fixture: source-record predicate"]
            }));
        }
    }
    let data = json!({"domains":studies.into_iter().map(|(_, study)|study).collect::<Vec<_>>()});
    for (id, data) in [("feature-recommendations", data), ("feature-cards", cards)] {
        let (start, end) = payload(&html, id);
        html = format!(
            "{}{}{}",
            &html[..start],
            data.to_string().replace('<', "\\u003c"),
            &html[end..]
        );
    }
    site.set_html_page(MAP_ROUTE.split_once('?').unwrap().0, &html);
    site
}

fn set_decision(page: &mut super::Chrome, value: &str) {
    page.eval(&format!("(()=>{{const s=document.querySelector({SELECT:?});s.focus();s.value={value:?};s.dispatchEvent(new Event('change'));}})()"));
    page.until("the graph decision is represented by the control and shared route", &format!(
        "document.querySelector({SELECT:?})?.value==={value:?} && (new URLSearchParams(location.hash.slice(1)).get('graphDecision')||'')==={value:?}"
    ));
    assert_eq!(
        page.eval("document.activeElement.dataset.key"),
        "graph:recommendation"
    );
}

fn expect_records(page: &mut super::Chrome, records: &[&str]) {
    let records = json!(records);
    page.until("only concepts with a matching source record are shown", &format!(r#"(()=>{{
        const wanted=new Set({records});
        const index=JSON.parse(document.querySelector('#feature-similarity').textContent);
        const expected=index.concepts.filter(c=>c.features.some(id=>wanted.has(id))).map(c=>c.id).sort();
        const actual=[...document.querySelectorAll('.star-node')].map(n=>n.dataset.conceptId).sort();
        return JSON.stringify(actual)===JSON.stringify(expected) &&
            document.querySelector('.atlas-result-summary')?.textContent==='Concepts · '+expected.length;
    }})()"#));
}

fn search(page: &mut super::Chrome, text: &str) {
    page.eval(&format!(
        "(()=>{{const q=document.querySelector('#q');q.value={text:?};q.dispatchEvent(new Event('input'));}})()"
    ));
    page.until(
        "the graph search is in the route",
        &format!("(new URLSearchParams(location.hash.slice(1)).get('q')||'')==={text:?}"),
    );
}

#[test]
fn graph_decisions_intersect_apps_coverage_and_mixed_concepts_on_the_same_record() {
    let Some(mut page) = chrome() else { return };
    let site = fixture();
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url(MAP_ROUTE));
        page.until(
            "the graph recommendation control",
            &format!("!!document.querySelector({SELECT:?})"),
        );
        assert_eq!(
            page.eval(&format!(
                "[...document.querySelector({SELECT:?}).options].map(o=>o.value)"
            )),
            json!([
                "", "add", "later", "keep", "adopt", "adapt", "defer", "omit"
            ])
        );
        // Native select typeahead works with a physical character key on desktop and phone.
        page.eval(&format!("document.querySelector({SELECT:?}).focus()"));
        key(&mut page, "o", "KeyO", 79);
        page.until(
            "native typeahead selects Omit and synchronizes its URL without losing focus",
            &format!("document.querySelector({SELECT:?}).value==='omit' && new URLSearchParams(location.hash.slice(1)).get('graphDecision')==='omit' && document.activeElement.dataset.key==='graph:recommendation'"),
        );
        expect_records(&mut page, &[PC, MANUAL]);
        for (choice, records) in [
            ("keep", vec![SYM]),
            ("adopt", vec![T3, CREATE]),
            ("adapt", vec![QUALITY]),
            ("defer", vec![NOTICE]),
            ("omit", vec![PC, MANUAL]),
            ("add", vec![T3, CREATE, QUALITY]),
            ("later", vec![PC, MANUAL, NOTICE]),
        ] {
            set_decision(&mut page, choice);
            expect_records(&mut page, &records);
        }
        set_decision(&mut page, "add");
        for app in ["t3", "ork", "pc"] {
            activate(&mut page, &format!("[data-key='app:{app}']"));
        }
        // Symphony keeps its worktree behavior. The same concept has an adopt from T3,
        // which must not make that concept an add result for Symphony alone.
        expect_records(&mut page, &[]);
        assert_eq!(
            page.eval("document.querySelector('.atlas-empty').textContent"),
            "No matching features."
        );
        set_decision(&mut page, "keep");
        expect_records(&mut page, &[SYM]);
        assert_eq!(
            page.eval("document.querySelector('.atlas-results .result small').textContent"),
            "Symphony"
        );
        activate(&mut page, ".star-node");
        page.until("the mixed comparison identifies only the source that matched", &format!(r#"(()=>{{
            const panel=document.querySelector('.concept-detail');if(!panel)return false;
            const matches=[...panel.querySelectorAll('[data-implementation]')].filter(n=>[...n.querySelectorAll('.kicker')].some(k=>k.textContent==='Matches current filters'));
            return panel.querySelectorAll('[data-comparison-system]').length===4 && matches.length===1 && matches[0].dataset.implementation==={SYM:?};
        }})()"#));
        page.eval("Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText:async text=>{window.lastCopied=text;}}})");
        activate(&mut page, "[data-concept-copy=link]");
        page.until("comparison copy retains the source-level filter context", r#"(()=>{
            if(!window.lastCopied)return false;const p=new URLSearchParams(new URL(window.lastCopied).hash.slice(1));
            return p.get('graphDecision')==='keep'&&p.get('apps')==='sym'&&p.get('c')==='f-8f2415ba59be';
        })()"#);
        key(&mut page, "Escape", "Escape", 27);
        for app in ["t3", "ork", "pc"] {
            activate(&mut page, &format!("[data-key='app:{app}']"));
        }
        set_decision(&mut page, "add");
        activate(&mut page, "[data-key='mode:missing']");
        // Orkas manual creation is missing but omitted; Paperclip's grouped variant is
        // adopted but has a Symphony comparison. Neither source satisfies both predicates.
        expect_records(&mut page, &[QUALITY]);
        let shared = page
            .eval("document.querySelector('#graph-link').value")
            .as_str()
            .unwrap()
            .to_owned();
        assert!(shared.contains("graphDecision=add") && shared.contains("mode=missing"));
        set_decision(&mut page, "omit");
        expect_records(&mut page, &[MANUAL]);
        page.eval("history.back()");
        expect_records(&mut page, &[QUALITY]);
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&shared);
        expect_records(&mut page, &[QUALITY]);
        assert_eq!(
            page.eval(&format!("document.querySelector({SELECT:?}).value")),
            "add"
        );
        assert_eq!(
            page.eval(
                "document.querySelector('[data-key=\"mode:missing\"]').getAttribute('aria-pressed')"
            ),
            "true"
        );
        for app in ["sym", "t3", "ork"] {
            activate(&mut page, &format!("[data-key='app:{app}']"));
        }
        expect_records(&mut page, &[]);
        for app in ["sym", "t3", "ork"] {
            activate(&mut page, &format!("[data-key='app:{app}']"));
        }
        activate(&mut page, "[data-key='mode:all']");
        expect_records(&mut page, &[T3, CREATE, QUALITY]);
        set_decision(&mut page, "");
        page.until(
            "clearing the graph decision restores the complete inventory",
            "document.querySelector('.atlas-result-summary').textContent==='Concepts · 1,424'",
        );
    }
}

#[test]
fn graph_search_reset_and_urls_keep_the_existing_recommendation_view_independent() {
    let Some(mut page) = chrome() else { return };
    let site = fixture();
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url(&format!("{MAP_ROUTE}#v=graph&graphDecision=add")));
        expect_records(&mut page, &[T3, CREATE, QUALITY]);
        search(&mut page, "f-3c0d9b421ec9");
        expect_records(&mut page, &[CREATE]);
        set_decision(&mut page, "keep");
        expect_records(&mut page, &[]);
        set_decision(&mut page, "");
        expect_records(&mut page, &[MANUAL, CREATE]);
        search(&mut page, "");
        page.until(
            "empty search and All decisions restore the full graph",
            "document.querySelector('.atlas-result-summary').textContent==='Concepts · 1,424'",
        );
        page.eval("location.hash='v=graph&graphDecision=unknown'");
        page.until("an unknown graph decision falls back to All decisions", &format!("document.querySelector({SELECT:?}).value==='' && document.querySelector('.atlas-result-summary').textContent==='Concepts · 1,424'"));
        page.eval("location.hash='v=recommendations&decision=adopt&graphDecision=omit'");
        page.until("the recommendation browser retains its own decision predicate", &format!(r#"(()=>{{
            const rows=[...document.querySelectorAll('.recommendation-card')].map(n=>n.dataset.id).sort();
            return document.querySelector('[data-key="rec:recDecision"]')?.value==='adopt' && JSON.stringify(rows)===JSON.stringify([{T3:?},{CREATE:?}].sort());
        }})()"#));
        activate(&mut page, "[data-view=graph]");
        expect_records(&mut page, &[PC, MANUAL]);
        assert_eq!(
            page.eval(&format!("document.querySelector({SELECT:?}).value")),
            "omit"
        );
    }
}

#[test]
fn published_add_filter_is_source_backed_and_controls_align_at_desktop_and_phone_widths() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    for (width, height, phone) in [(1440, 900, false), (390, 844, true), (320, 844, true)] {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url(MAP_ROUTE));
        page.until(
            "the aligned graph filter fields",
            "!!document.querySelector('.recommendation-field select')",
        );
        assert_eq!(page.eval(r#"(()=>{
            const apps=[...document.querySelectorAll('.atlas-toolbar .app-toggles button')], coverage=[...document.querySelectorAll('.atlas-toolbar .discovery button')];
            const select=document.querySelector('select[data-key="graph:recommendation"]');
            const boxes=[...apps,...coverage,select].map(e=>e.getBoundingClientRect());
            const controls=boxes.every(r=>Math.abs(r.height-boxes[0].height)<1 && r.left>=0 && r.right<=innerWidth);
            const clear=boxes.every((a,i)=>boxes.slice(i+1).every(b=>a.right<=b.left||b.right<=a.left||a.bottom<=b.top||b.bottom<=a.top));
            const a=apps[0].getBoundingClientRect(),c=coverage[0].getBoundingClientRect(),s=select.getBoundingClientRect();
            return controls&&clear&&Math.abs(c.y-s.y)<1&&(innerWidth>700?Math.abs(a.y-c.y)<1:Math.abs(a.x-c.x)<1)&&
                select.getAttribute('aria-label')==='Recommendation'&&document.documentElement.scrollWidth<=innerWidth;
        })()"#),true,"aligned controls at {width}px");
        set_decision(&mut page, "add");
        activate(&mut page, "[data-key='mode:missing']");
        page.until(
            "the source-backed missing additions have the published concept count",
            "document.querySelector('.atlas-result-summary').textContent==='Concepts · 290'",
        );
        assert_eq!(page.eval(r#"(()=>{
            const g=JSON.parse(document.querySelector('#feature-graph').textContent),s=JSON.parse(document.querySelector('#feature-similarity').textContent);
            const r=JSON.parse(document.querySelector('#feature-recommendations').textContent), decisions=new Map(r.domains.flatMap(d=>d.features).map(f=>[f.id,f.decision]));
            const compared=new Set(g.edges.filter(e=>e.r!=='depends').flatMap(e=>e.a.startsWith('sym:')?[e.b]:e.b.startsWith('sym:')?[e.a]:[]));
            const eligible=new Set(g.nodes.filter(n=>n.s!=='sym'&&n.k!=='m'&&!compared.has(n.id)&&['adopt','adapt'].includes(decisions.get(n.id))).map(n=>n.id));
            return s.concepts.filter(c=>c.features.some(id=>eligible.has(id))).length;
        })()"#),290);
    }
}
