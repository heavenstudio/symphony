//! Actual evaluation Markdown embeds and the portable report's offline user paths.
use super::super::{chrome, components::key, restored::Native};
use super::sandbox::{frame_activate, frame_eval, frame_until};
use super::{MAP_ROUTE, SCREENS, activate, map_site};
use serde_json::json;

const REPORT: &str = "/docs/product/analysis/merge-evaluation/presentation.html";

#[test]
fn all_report_chapters_and_decisions_have_direct_keyboard_navigation() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url(&format!("{REPORT}?raw")));
        for (index, id) in [
            "recommendation",
            "backend",
            "client",
            "agents",
            "features",
            "survey",
            "decisions",
        ]
        .iter()
        .enumerate()
        {
            if index > 0 {
                activate(&mut page, "#next");
            }
            page.until("the chapter with correct direct route and position",&format!("document.querySelector('#{id}').checkVisibility() && document.querySelector('#position').textContent === '{} / 7'",index+1));
        }
        assert_eq!(
            page.eval("document.querySelectorAll('#decisions .decision-body').length"),
            16
        );
        assert_eq!(page.eval("document.querySelector('#next').disabled"), true);
        activate(&mut page, "#previous");
        assert_eq!(page.eval("location.hash"), "#survey");
        // The phone chapter select and desktop chapter links both use semantic hash URLs.
        page.eval("location.hash='backend'");
        page.until("a shared backend link opens its real finding", "document.querySelector('#backend').checkVisibility() && document.querySelector('#backend').textContent.includes('Rust')");
        assert_eq!(
            page.eval("document.documentElement.scrollWidth <= innerWidth"),
            true
        );
        page.eval("location.hash='recommendation'");
        page.until(
            "the introductory chapter is ready for keyboard reading",
            "document.querySelector('#recommendation').checkVisibility()",
        );
        page.eval("document.querySelector('#recommendation h1').focus()");
        key(&mut page, "ArrowRight", "ArrowRight", 39);
        page.until(
            "arrow chapter navigation from reading text",
            "document.querySelector('#backend').checkVisibility()",
        );
    }
}

#[test]
fn the_actual_markdown_report_contains_operable_graph_and_presentation_blocks() {
    let Some(mut page) = chrome() else { return };
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let files = [
        "docs/product/analysis/merge-evaluation.md",
        "docs/product/analysis/merge-feature-map/feature-map.html",
        "docs/product/analysis/merge-evaluation/presentation.html",
        "docs/product/analysis/merge-feature-map/feature-map.cards.json",
    ];
    let texts: Vec<_> = files
        .iter()
        .map(|path| std::fs::read_to_string(root.join(path)).unwrap())
        .collect();
    let documents: Vec<_> = files
        .iter()
        .zip(texts.iter())
        .map(|(path, text)| (*path, text.as_str()))
        .collect();
    let site = Native::start_committed(None, "main", &documents, None);
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url("/docs/product/analysis/merge-evaluation.md#explore-features"));
        page.until("the native report's interactive graph is drawn directly in its section", "document.querySelector('.interactive-view iframe[title=\"Explore the feature graph\"]') !== null");
        assert_eq!(
            page.eval("document.querySelector('.interactive-view iframe').getAttribute('sandbox')"),
            "allow-scripts"
        );
        let src =
            page.eval("document.querySelector('.interactive-view iframe').getAttribute('src')");
        let (path, query) = src.as_str().unwrap().split_once('?').unwrap();
        assert_eq!(path, MAP_ROUTE.split_once('?').unwrap().0);
        assert!(symphony_api::asks_for_file(query));
        // The real document renderer names a local file by its twelve-digit cache validator.
        let validator = query
            .strip_prefix("v=")
            .unwrap()
            .strip_suffix("&raw")
            .unwrap();
        assert_eq!(validator.len(), 12);
        assert!(validator.bytes().all(|byte| byte.is_ascii_hexdigit()));
        assert_eq!(
            page.eval("document.querySelector('.interactive-view iframe').tabIndex"),
            0
        );
        assert_eq!(page.eval("document.querySelector('.interactive-view iframe').parentElement.querySelector('.mockup-open')"),json!(null));
        frame_until(
            &mut page,
            "the actual report's default atlas runs inside its section",
            "document.querySelector('.atlas-map')?.dataset.level==='regions' && document.querySelectorAll('[data-region-id]').length===11 && !document.querySelector('.star-node')",
        );
        frame_eval(
            &mut page,
            "location.hash='v=graph&f=ork:agents-commander.agent-create-manual'",
        );
        frame_until(
            &mut page,
            "the native report graph selects its actual source record",
            "document.querySelector('.det h3')?.textContent==='Create an agent by hand' && document.querySelector('.det .what')?.textContent==='You can name an agent and choose how it runs. It starts without tools, and you can refine it later in the editor.'",
        );
        let concept = super::sandbox::frame_eval(
            &mut page,
            "JSON.parse(document.querySelector('#feature-similarity').textContent).concepts.find(c=>c.features.includes('ork:agents-commander.agent-create-manual')).id",
        );
        let concept = concept.as_str().expect("concept for the Orkas source");
        frame_activate(&mut page, ".det .close");
        frame_activate(
            &mut page,
            &format!(".star-node[data-concept-id='{concept}']"),
        );
        frame_until(
            &mut page,
            "keyboard opens the comparison containing the original Orkas source",
            "document.querySelectorAll('.concept-detail [data-comparison-system]').length===4 && !!document.querySelector('.concept-detail [data-implementation=\"ork:agents-commander.agent-create-manual\"]')",
        );
        assert_eq!(
            page.eval("location.pathname"),
            "/docs/product/analysis/merge-evaluation.md"
        );
        assert_eq!(
            page.eval("document.documentElement.scrollWidth <= innerWidth"),
            true
        );
    }
}
