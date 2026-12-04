//! Recommendation decisions are displayed from accepted data; missing records remain pending.
use super::super::{chrome, components::key};
use super::{MAP_ROUTE, SCREENS, activate, map_site};
use serde_json::{Value, json};
const ID: &str = "ork:agents-commander.spec-quality-gate";
const SOURCE: &str = "pc:pc-plugins-mcp-tools.skill-content-audit";
const RATIONALE: &str = "Fixture: the accepted domain study supplies this exact rationale.";
const TRADEOFF: &str = "Fixture: keep this exact trade-off visible.";

fn fixture() -> super::Site {
    fixture_data(
        json!({"domains":[{"domain":"verification","synthesis":"Fixture: the reviewed domain synthesis.","features":[{"id":ID,"decision":"adapt","rationale":RATIONALE,"source":[ID,SOURCE],"evidence":["ork:src/main/quality/index.ts"],"alternatives":[SOURCE],"tradeoff":TRADEOFF}]}]}),
    )
}

fn fixture_data(data: Value) -> super::Site {
    let site = map_site();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/product/analysis/merge-feature-map/feature-map.html");
    let html = std::fs::read_to_string(path).unwrap();
    let marker = "<script type=\"application/json\" id=\"feature-recommendations\">";
    let start = html.find(marker).unwrap() + marker.len();
    let end = start + html[start..].find("</script>").unwrap();
    let html = format!("{}{}{}", &html[..start], data, &html[end..]);
    site.set_html_page(MAP_ROUTE.split_once('?').unwrap().0, &html);
    site
}
fn select(page: &mut super::Chrome, key: &str, value: &str) {
    page.eval(&format!("(() => {{ const s=document.querySelector('select[data-key=\"rec:{key}\"]');s.value={value:?};s.dispatchEvent(new Event('change')); }})()"));
}
fn search(page: &mut super::Chrome, text: &str) {
    page.eval(&format!("(() => {{ const q=document.querySelector('#q');q.value={text:?};q.dispatchEvent(new Event('input')); }})()"));
    page.until(
        "the recommendation search is in its shareable route",
        &format!("new URLSearchParams(location.hash.slice(1)).get('q')==={text:?}"),
    );
}

#[test]
fn entire_inventory_filters_and_exact_accepted_detail_work_with_pending_source_traversal() {
    let Some(mut page) = chrome() else { return };
    let site = fixture();
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url(&format!("{MAP_ROUTE}#v=recommendations")));
        page.until("the entire user feature inventory is represented without inferred decisions", "document.querySelector('.recommendation-status')?.textContent==='1,619 features · 1 reviewed · 1,618 pending' && document.querySelectorAll('.recommendation-card').length===24");
        select(&mut page, "what", "internals");
        assert_eq!(
            page.eval("document.querySelector('.recommendation-status').textContent"),
            "43 underlying mechanisms · 0 reviewed · 43 pending"
        );
        select(&mut page, "what", "features");
        select(&mut page, "dom", "verification");
        select(&mut page, "recDecision", "adapt");
        assert_eq!(
            page.eval("document.querySelector('.recommendation-status').textContent"),
            "1 feature · 1 reviewed · 0 pending"
        );
        assert_eq!(
            page.eval("document.querySelector('.recommendation-synthesis').textContent"),
            "Fixture: the reviewed domain synthesis."
        );
        activate(&mut page, &format!(".recommendation-card[data-id='{ID}']"));
        page.until("the exact reviewed recommendation leads the inspector",&format!("document.querySelector('.recommendation-detail .reason')?.textContent==={RATIONALE:?} && document.querySelector('.recommendation-detail .tradeoff')?.textContent==={TRADEOFF:?} && document.querySelector('.recommendation-detail').dataset.decision==='adapt'"));
        assert_eq!(
            page.eval("document.querySelector('.recommendation-evidence code').textContent"),
            "ork:src/main/quality/index.ts"
        );
        activate(
            &mut page,
            &format!(".recommendation-detail [data-source-id='{SOURCE}']"),
        );
        page.until("a source feature opens with an honest pending state and actual purpose",&format!("new URLSearchParams(location.hash.slice(1)).get('f')==={SOURCE:?} && document.querySelector('.recommendation-detail .decision-badge').textContent==='Review pending' && document.querySelector('.det .what').textContent.length>0"));
        assert_eq!(
            page.eval("document.querySelector('.recommendation-detail .reason')"),
            Value::Null
        );
        page.eval("history.back()");
        page.until("Back restores the original accepted recommendation",&format!("document.querySelector('.recommendation-detail .reason')?.textContent==={RATIONALE:?}"));
        let shared = page
            .eval("document.querySelector('#graph-link').value")
            .as_str()
            .unwrap()
            .to_owned();
        assert!(shared.contains("v=recommendations"));
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&shared);
        page.until("the shared recommendation restores its exact decision",&format!("document.querySelector('.recommendation-detail .reason')?.textContent==={RATIONALE:?}"));
        key(&mut page, "Escape", "Escape", 27);
        page.until("Escape closes its feature detail and restores card focus",&format!("document.querySelector('.det .what')===null && document.activeElement.dataset.id==={ID:?}"));
        select(&mut page, "dom", "");
        select(&mut page, "recDecision", "");
        search(&mut page, "accepted domain study supplies");
        assert_eq!(
            page.eval("document.querySelectorAll('.recommendation-card').length"),
            1
        );
        assert_eq!(page.eval("document.querySelector('[data-view=recommendations]').getAttribute('aria-selected')"),"true");
        assert_eq!(
            page.eval("document.documentElement.scrollWidth<=innerWidth"),
            true
        );
    }
}

#[test]
fn empty_apps_pending_filter_and_unknown_route_values_remain_faithful() {
    let Some(mut page) = chrome() else { return };
    let site = fixture();
    page.open(&site.url(&format!(
        "{MAP_ROUTE}#v=recommendations&decision=not-a-verdict&what=modules"
    )));
    page.until("invalid scope and decision retain the user inventory", "document.querySelector('.recommendation-status')?.textContent==='1,619 features · 1 reviewed · 1,618 pending'");
    select(&mut page, "recDecision", "pending");
    assert_eq!(
        page.eval("document.querySelector('.recommendation-status').textContent"),
        "1,618 features · 0 reviewed · 1,618 pending"
    );
    for sys in ["sym", "t3", "ork", "pc"] {
        activate(&mut page, &format!("[data-key='rec-app:{sys}']"));
    }
    assert_eq!(
        page.eval("document.querySelectorAll('.recommendation-card').length"),
        0
    );
    assert_eq!(
        page.eval("document.querySelector('.empty').textContent"),
        "No matching features."
    );
    page.eval("history.back()");
    page.until("Back restores the last included app and pending records", "document.querySelectorAll('.recommendation-card').length>0 && document.querySelectorAll('.app-toggles [aria-pressed=true]').length===1");
}

#[test]
fn embedded_recommendations_match_the_published_reviewed_data() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/product/analysis/merge-feature-map");
    let expected: Value =
        serde_json::from_slice(&std::fs::read(root.join("feature-recommendations.json")).unwrap())
            .unwrap();
    let html = std::fs::read_to_string(root.join("feature-map.html")).unwrap();
    let marker = "<script type=\"application/json\" id=\"feature-recommendations\">";
    let start = html.find(marker).unwrap() + marker.len();
    let end = start + html[start..].find("</script>").unwrap();
    let actual: Value = serde_json::from_str(&html[start..end]).unwrap();
    assert_eq!(actual, expected);
    let graph: Value =
        serde_json::from_slice(&std::fs::read(root.join("feature-graph.json")).unwrap()).unwrap();
    let nodes: std::collections::HashMap<_, _> = graph["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| (n["id"].as_str().unwrap(), n))
        .collect();
    let mut ids = std::collections::HashSet::new();
    let mut domains = std::collections::HashSet::new();
    for domain in expected["domains"].as_array().unwrap() {
        let name = domain["domain"].as_str().unwrap();
        assert!(domains.insert(name));
        assert!(!domain["synthesis"].as_str().unwrap().trim().is_empty());
        let records = domain["features"].as_array().unwrap();
        assert_eq!(
            records.len(),
            nodes.values().filter(|node| node["d"] == name).count(),
            "accepted domain {name} omits inventory records"
        );
        for record in records {
            let id = record["id"].as_str().unwrap();
            assert!(ids.insert(id), "duplicate recommendation {id}");
            assert_eq!(nodes[id]["d"], name);
            assert!(
                ["keep", "adopt", "adapt", "defer", "omit"]
                    .iter()
                    .any(|v| record["decision"] == *v)
            );
            assert!(!record["rationale"].as_str().unwrap().trim().is_empty());
            // An omitted behavior can have no selected implementation source. Its own ID,
            // rationale and evidence still identify exactly what was assessed.
            assert!(record["source"].is_array());
            assert!(!record["evidence"].as_array().unwrap().is_empty());
            for source in record["source"].as_array().unwrap() {
                assert!(nodes.contains_key(source.as_str().unwrap()));
            }
            for alternative in record["alternatives"].as_array().into_iter().flatten() {
                assert!(nodes.contains_key(alternative.as_str().unwrap()));
            }
            for evidence in record["evidence"].as_array().unwrap() {
                assert!(!evidence.as_str().unwrap().trim().is_empty());
            }
        }
    }
}

#[test]
fn omitted_behavior_keeps_its_exact_reason_and_evidence_without_an_empty_source_section() {
    let Some(mut page) = chrome() else { return };
    let id = "ork:agents-commander.source-priority";
    let reason = "Fixture: omit this behavior rather than select an implementation source.";
    let site = fixture_data(
        json!({"domains":[{"domain":"agent-roles","synthesis":"Fixture domain.","features":[{"id":id,"decision":"omit","rationale":reason,"source":[],"evidence":["ork:src/main/features/agents.ts"]}]}]}),
    );
    page.open(&site.url(&format!("{MAP_ROUTE}#v=recommendations&f={id}")));
    page.until("an omitted feature retains its exact assessed identity and rationale",&format!("document.querySelector('.recommendation-detail')?.dataset.decision==='omit' && document.querySelector('.recommendation-detail .reason').textContent==={reason:?} && document.querySelector('.det .what').textContent.length>0"));
    assert_eq!(
        page.eval("document.querySelector('.recommendation-detail ul')"),
        Value::Null
    );
    assert_eq!(
        page.eval("document.querySelector('.recommendation-evidence code').textContent"),
        "ork:src/main/features/agents.ts"
    );
}
