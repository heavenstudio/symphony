//! The published explorers inside the app's real allow-scripts frame. DevTools reads that opaque
//! frame directly; no production message bridge or access to its parent is added for these tests.
use super::super::{STALL, chrome, chrome::Chrome, components::key};
use super::{MAP_ROUTE, SCREENS, map_site};
use serde_json::{Value, json};

const REPORT: &str = "/docs/product/analysis/merge-evaluation/presentation.html";
const CREATE: &str = "ork:agents-commander.agent-create-manual";

/// Evaluate in the app's first HTML frame, preserving its origin restrictions.
pub(super) fn frame_eval(page: &mut Chrome, expression: &str) -> Value {
    frame_eval_at(page, &[0], expression)
}

/// Follow frame indices from the app; [0, 0] is the report's embedded graph. A navigation replaces
/// its context, so every read resolves the current frame and releases its debugging sessions.
pub(super) fn frame_eval_at(page: &mut Chrome, path: &[usize], expression: &str) -> Value {
    frame_eval_at_with(page, path, expression, |_, _| {})
}

/// Both replies happen before the expression runs. Other protocol errors and JavaScript
/// exceptions remain failures; neither a bound nor an assertion changes for a replacement.
fn replaced_frame_error(message: &str) -> bool {
    let Some((method, error)) = message.split_once(": ") else {
        return false;
    };
    let (code, expected) = match method {
        "Page.createIsolatedWorld" => (-32602, "No frame for given id found"),
        "Runtime.evaluate" => (-32000, "Cannot find context with specified id"),
        _ => return false,
    };
    serde_json::from_str::<Value>(error)
        .is_ok_and(|error| error["code"] == code && error["message"] == expected)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ResolutionStage {
    Frame,
    World,
}

fn frame_eval_at_with(
    page: &mut Chrome,
    path: &[usize],
    expression: &str,
    mut resolved: impl FnMut(&mut Chrome, ResolutionStage),
) -> Value {
    let mut answer = None;
    test_time::until_true("the iframe's current execution context", STALL, || {
        answer = frame_eval_once(page, path, expression, &mut resolved);
        answer.is_some()
    })
    .unwrap_or_else(|stall| panic!("{stall}"));
    answer.expect("the resolved frame evaluation")
}

fn frame_eval_once(
    page: &mut Chrome,
    path: &[usize],
    expression: &str,
    resolved: &mut impl FnMut(&mut Chrome, ResolutionStage),
) -> Option<Value> {
    let mut tree = page.call("Page.getFrameTree", json!({}))["frameTree"].clone();
    let targets = page.browser_call("Target.getTargets", json!({}));
    let targets = targets["targetInfos"].as_array().expect("browser targets");
    let mut sessions: Vec<String> = Vec::new();
    for &index in path {
        let parent = &tree["frame"]["id"];
        let child = tree["childFrames"][index].clone();
        let separate = targets
            .iter()
            .filter(|target| {
                target["type"] == "iframe"
                    && (target["parentId"] == *parent || target["parentFrameId"] == *parent)
            })
            .nth(index);
        if let Some(target) = separate {
            let session = page.browser_call(
                "Target.attachToTarget",
                json!({"targetId": target["targetId"], "flatten": true}),
            )["sessionId"]
                .as_str()
                .expect("the frame's debugging session")
                .to_string();
            tree = page.call_on(&session, "Page.getFrameTree", json!({}))["frameTree"].clone();
            sessions.push(session);
        } else if child["frame"]["id"].is_string() {
            tree = child;
        } else {
            for session in sessions.iter().rev() {
                page.browser_call("Target.detachFromTarget", json!({"sessionId": session}));
            }
            // Mounting the iframe element precedes the event that attaches its document's frame.
            return None;
        }
    }
    let session = sessions.last().map(String::as_str);
    resolved(page, ResolutionStage::Frame);
    let result = page
        .create_isolated_world(
            session,
            tree["frame"]["id"].as_str().expect("the selected frame id"),
        )
        .and_then(|world| {
            resolved(page, ResolutionStage::World);
            page.evaluate_in_context(
                session,
                world["executionContextId"]
                    .as_u64()
                    .expect("the frame's context id"),
                expression,
            )
        });
    for session in sessions.iter().rev() {
        page.browser_call("Target.detachFromTarget", json!({"sessionId": session}));
    }
    let result = match result {
        Ok(result) => result,
        Err(error) if replaced_frame_error(&error.to_string()) => return None,
        Err(error) => panic!("{error}"),
    };
    assert!(
        result["exceptionDetails"].is_null(),
        "{expression}: {result}"
    );
    Some(result["result"]["value"].clone())
}

pub(super) fn frame_until(page: &mut Chrome, what: &str, expression: &str) {
    frame_until_at(page, &[0], what, expression);
}

pub(super) fn frame_until_at(page: &mut Chrome, path: &[usize], what: &str, expression: &str) {
    test_time::until_true(what, STALL, || {
        frame_eval_at(page, path, expression) == json!(true)
    })
    .unwrap_or_else(|stall| panic!("{stall}"));
}

pub(super) fn frame_activate(page: &mut Chrome, selector: &str) {
    frame_activate_at(page, &[0], selector);
}

pub(super) fn frame_activate_at(page: &mut Chrome, path: &[usize], selector: &str) {
    frame_until_at(
        page,
        path,
        &format!("the frame's visible {selector}"),
        &format!("document.querySelector({selector:?})?.checkVisibility() === true"),
    );
    frame_focus_at(page, path, selector);
    key(page, "Enter", "Enter", 13);
}

fn frame_focus_at(page: &mut Chrome, path: &[usize], selector: &str) {
    // Enter the frame first, as Tab does. A child script alone cannot steal the outer page's focus.
    for (depth, index) in path.iter().enumerate() {
        let focus = format!("document.querySelectorAll('iframe')[{index}].focus()");
        if depth == 0 {
            page.eval(&focus);
        } else {
            frame_eval_at(page, &path[..depth], &focus);
        }
    }
    frame_eval_at(
        page,
        path,
        &format!("document.querySelector({selector:?}).focus()"),
    );
    assert_eq!(
        frame_eval_at(
            page,
            path,
            &format!("document.activeElement.matches({selector:?})")
        ),
        json!(true),
        "the keyboard target must actually have focus: {selector}"
    );
}

#[test]
fn only_known_replacement_replies_retry_a_frame_evaluation() {
    for (message, expected) in [
        (
            "Runtime.evaluate: {\"code\":-32000,\"message\":\"Cannot find context with specified id\"}",
            true,
        ),
        (
            "Page.createIsolatedWorld: {\"code\":-32602,\"message\":\"No frame for given id found\"}",
            true,
        ),
        (
            "Page.createIsolatedWorld: {\"code\":-32000,\"message\":\"No frame for given id found\"}",
            false,
        ),
        (
            "Runtime.evaluate: {\"code\":-32602,\"message\":\"No frame for given id found\"}",
            false,
        ),
        (
            "Page.createIsolatedWorld: {\"code\":-32602,\"message\":\"Invalid parameters\"}",
            false,
        ),
        (
            "Runtime.evaluate: {\"code\":-32602,\"message\":\"Cannot find context with specified id\"}",
            false,
        ),
        (
            "Page.createIsolatedWorld: {\"code\":-32000,\"message\":\"Cannot find context with specified id\"}",
            false,
        ),
        (
            "Runtime.evaluate: {\"code\":-32000,\"message\":\"Execution context was destroyed.\"}",
            false,
        ),
        (
            "Runtime.evaluate: {\"code\":-32000,\"message\":\"Session with given id not found\"}",
            false,
        ),
        ("Runtime.evaluate: stalled", false),
    ] {
        assert_eq!(replaced_frame_error(message), expected, "{message}");
    }
}

#[test]
fn a_frame_replaced_before_world_creation_is_resolved_again() {
    let Some(mut page) = chrome() else { return };
    let site = super::super::site();
    let host = "/docs/analysis/frame-host.html";
    let first = "/docs/analysis/frame-first.html";
    let second = "/docs/analysis/frame-second.html";
    site.set_html_page(first, "<!doctype html><h1>First</h1>");
    site.set_html_page(second, "<!doctype html><h1>Replacement</h1>");
    // A same-origin frame keeps this case in the host's CDP session, so removal produces
    // the exact missing-frame response, independently of an out-of-process target's lifetime.
    site.set_html_page(
        host,
        &format!("<!doctype html><iframe src=\"{first}?raw\"></iframe>"),
    );
    page.open(&site.url(&format!("{host}?raw")));
    frame_until(
        &mut page,
        "the original frame document",
        "document.querySelector('h1')?.textContent === 'First'",
    );
    let (mut frames, mut worlds) = (0, 0);
    let answer = frame_eval_at_with(
        &mut page,
        &[0],
        "(() => { globalThis.reads = (globalThis.reads || 0) + 1; return [document.querySelector('h1').textContent, globalThis.reads]; })()",
        |page, stage| match stage {
            ResolutionStage::Frame => {
                frames += 1;
                if frames == 1 {
                    page.eval(&format!(
                        "new Promise(resolve => {{
                        const old = document.querySelector('iframe');
                        const next = old.cloneNode(false);
                        next.addEventListener('load', () => resolve(true), {{once:true}});
                        next.src = {second:?} + '?raw';
                        old.replaceWith(next);
                    }})"
                    ));
                }
            }
            ResolutionStage::World => worlds += 1,
        },
    );
    assert_eq!(
        frames, 2,
        "the removed frame must be resolved exactly once again"
    );
    assert_eq!(
        worlds, 1,
        "only the replacement can supply an execution world"
    );
    assert_eq!(
        answer,
        json!(["Replacement", 1]),
        "the expression runs once"
    );
}

#[test]
fn a_replaced_iframe_is_evaluated_in_its_new_context() {
    let Some(mut page) = chrome() else { return };
    let site = super::super::site();
    let first = "/docs/analysis/frame-first.html";
    let second = "/docs/analysis/frame-second.html";
    site.set_html_page(
        first,
        "<!doctype html><html><body><h1>First</h1></body></html>",
    );
    site.set_html_page(
        second,
        "<!doctype html><html><body><h1>Replacement</h1></body></html>",
    );
    page.open(&site.url(first));
    page.until(
        "the first HTML document has its sandboxed frame",
        "document.querySelector('.html-frame') !== null",
    );
    frame_until(
        &mut page,
        "the first iframe document is ready",
        "document.querySelector('h1')?.textContent === 'First'",
    );

    let mut worlds = 0;
    let text = frame_eval_at_with(
        &mut page,
        &[0],
        "document.querySelector('h1').textContent",
        |page, stage| {
            if stage != ResolutionStage::World {
                return;
            }
            worlds += 1;
            if worlds == 1 {
                // Navigate after resolving its world and wait on the replacement's actual load. The
                // old id is then refused before the expression runs; the helper must resolve again.
                page.eval(&format!(
                    "new Promise(resolve => {{
                const frame = document.querySelector('.html-frame');
                frame.addEventListener('load', () => resolve(true), {{once:true}});
                frame.src = {second:?} + '?raw';
            }})"
                ));
            }
        },
    );
    assert_eq!(
        worlds, 2,
        "the obsolete world must be replaced exactly once"
    );
    assert_eq!(text, json!("Replacement"));
    assert_eq!(frame_eval(&mut page, "self.origin"), json!("null"));
    assert_eq!(
        page.eval("document.querySelector('.html-frame').getAttribute('sandbox')"),
        json!("allow-scripts")
    );
}

#[test]
fn graph_deep_links_and_keyboard_selection_work_inside_the_opaque_viewer() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    let route = MAP_ROUTE.split_once('?').unwrap().0;
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url(&format!("{route}#v=table")));
        page.until(
            "the viewer passes its entry fragment into its unchanged sandbox",
            "document.querySelector('iframe.html-frame')?.getAttribute('sandbox') === 'allow-scripts' &&
             document.querySelector('iframe.html-frame')?.getAttribute('src').endsWith('?raw#v=table')",
        );
        frame_until(
            &mut page,
            "the linked table inside the frame",
            "document.querySelector('.views [data-view=table]')?.getAttribute('aria-selected') === 'true'",
        );

        // A shell navigation on the same document updates the frame without decoding its state.
        let fragment = format!("#v=graph&map=links&d=agent-roles&f={CREATE}");
        page.eval(&format!("location.hash = {fragment:?}"));
        page.until(
            "the viewer passes the changed fragment to its file",
            &format!(
                "document.querySelector('iframe.html-frame').getAttribute('src').endsWith({fragment:?})"
            ),
        );
        frame_until(
            &mut page,
            "the selected labeled feature inside the frame",
            &format!(
                "document.querySelector('.graph-node[data-id={CREATE:?}]') !== null &&
                 document.querySelector('.det h3')?.textContent === 'Create an agent by hand'"
            ),
        );
        assert_eq!(frame_eval(&mut page, "self.origin"), json!("null"));
        let summary = frame_eval(
            &mut page,
            &format!(
                "JSON.parse(document.querySelector('#feature-summaries').textContent)[{CREATE:?}]"
            ),
        );
        assert!(summary.as_str().is_some_and(|text| !text.is_empty()));
        assert_eq!(
            frame_eval(
                &mut page,
                "document.querySelector('.det .what').textContent"
            ),
            summary
        );
        assert_eq!(
            frame_eval(
                &mut page,
                "document.querySelector('.det .source-description').textContent"
            ),
            json!(
                "A person opens the create modal, picks a name, description and runtime (in-process or a local CLI). The new agent starts with no tools and is then refined in its editor chat or detail page."
            )
        );
        let escape_from = if phone {
            ".det .close".to_string()
        } else {
            format!(".graph-node[data-id='{CREATE}']")
        };
        frame_focus_at(&mut page, &[0], &escape_from);
        key(&mut page, "Escape", "Escape", 27);
        frame_until(
            &mut page,
            "the feature details closed in the frame",
            "document.querySelector('.det .what') === null",
        );
        frame_activate(&mut page, &format!(".graph-node[data-id='{CREATE}']"));
        frame_until(
            &mut page,
            "keyboard selection reopened its exact feature explanation",
            &format!(
                "document.querySelector('.det h3')?.textContent === 'Create an agent by hand' &&
                 document.querySelector('.det .what')?.textContent === {summary}"
            ),
        );
        assert_eq!(page.eval("location.pathname"), json!(route));
        assert_eq!(
            page.eval("document.querySelector('iframe.html-frame').getAttribute('sandbox')"),
            json!("allow-scripts")
        );
    }
}

#[test]
fn report_chapters_and_cross_document_links_stay_usable_inside_the_viewer() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url(&format!("{REPORT}#recommendation")));
        page.until(
            "the HTML presentation is sandboxed at its chapter entry",
            "document.querySelector('iframe.html-frame')?.getAttribute('src').endsWith('?raw#recommendation')",
        );
        frame_until(
            &mut page,
            "the opening report chapter",
            "document.querySelector('#recommendation')?.checkVisibility() === true",
        );
        frame_activate(&mut page, "#next");
        frame_until(
            &mut page,
            "the next report chapter inside the sandbox",
            "document.querySelector('#backend')?.checkVisibility() === true && location.hash === '#backend'",
        );
        frame_activate(&mut page, "#backend a[href$='#merge-backend']");
        frame_until(
            &mut page,
            "the backend card options open in the source dialog",
            "document.querySelector('#source')?.open === true &&
             document.querySelector('#source-title')?.textContent === 'Backend' &&
             document.querySelectorAll('#source-detail li').length === 4",
        );
        assert_eq!(
            frame_eval(
                &mut page,
                "Array.from(document.querySelectorAll('#source-detail li'), item => item.textContent)"
            ),
            json!([
                "A · Port Symphony into T3 Code in stages. Recommended.",
                "B · Reimplement the T3 Code server contract in Rust.",
                "C · Keep two servers behind one address.",
                "D · Keep separate applications and link them."
            ])
        );
        assert_eq!(
            frame_eval(&mut page, "document.querySelector('#source-address').value"),
            json!(site.url("/docs/engineering/analysis/merge-one-backend.md#merge-backend"))
        );
        frame_activate(&mut page, "#close-source");
        frame_until(
            &mut page,
            "closing the source dialog restores its chapter and link focus",
            "!document.querySelector('#source').open &&
             document.activeElement.matches('#backend a[href$=\"#merge-backend\"]')",
        );
        assert_eq!(page.eval("location.pathname"), json!(REPORT));
        frame_activate(&mut page, "#previous");
        frame_until(
            &mut page,
            "the previous report chapter",
            "document.querySelector('#recommendation')?.checkVisibility() === true",
        );
        frame_activate(&mut page, "#recommendation .reading a[data-excerpt]");
        frame_until(
            &mut page,
            "a finding's source excerpt opens inside the frame",
            "document.querySelector('#source')?.open === true &&
             document.querySelector('#source-title')?.textContent === 'Work and agent identity'",
        );
        assert_eq!(
            frame_eval(
                &mut page,
                "document.querySelector('#source-detail').textContent"
            ),
            json!(
                "The four-way comparison follows who owns the work, what makes an agent last across projects, how a person grants permissions and where an answer is recorded."
            )
        );
        frame_activate(&mut page, "#close-source");
        let graph_link = ".graph-link[href='#features']";
        frame_activate(&mut page, graph_link);
        frame_until(
            &mut page,
            "the report opens its embedded graph chapter",
            "location.hash === '#features' && document.querySelector('#features').checkVisibility() &&
             document.querySelector('#feature-explorer').getAttribute('sandbox') === 'allow-scripts'",
        );
        frame_until_at(
            &mut page,
            &[0, 0],
            "the report's default graph draws its feature atlas",
            "document.querySelector('.atlas-map')?.dataset.level==='regions' && document.querySelectorAll('[data-region-id]').length===11 && !document.querySelector('.star-node')",
        );
        frame_eval(
            &mut page,
            &format!("location.hash = '#features?v=graph&f={CREATE}'"),
        );
        frame_until_at(
            &mut page,
            &[0, 0],
            "a feature deep link opens inside the report atlas",
            &format!(
                "document.querySelector('.atlas-feature[data-id={CREATE:?}]') !== null &&
                document.querySelector('.det h3')?.textContent === 'Create an agent by hand'"
            ),
        );
        let concept = frame_eval_at(
            &mut page,
            &[0, 0],
            &format!(
                "JSON.parse(document.querySelector('#feature-similarity').textContent).concepts.find(c=>c.features.includes({CREATE:?})).id"
            ),
        );
        let concept = concept.as_str().expect("concept for the selected source");
        frame_activate_at(&mut page, &[0, 0], ".det .close");
        frame_activate_at(
            &mut page,
            &[0, 0],
            &format!(".star-node[data-concept-id='{concept}']"),
        );
        frame_until_at(
            &mut page,
            &[0, 0],
            "a concept selected inside the report shows all apps and the actual source purpose",
            "document.querySelectorAll('.concept-detail [data-comparison-system]').length===4 &&
             document.querySelector('.concept-detail [data-implementation=\"ork:agents-commander.agent-create-manual\"] .what')?.textContent === 'You can name an agent and choose how it runs. It starts without tools, and you can refine it later in the editor.'",
        );
        frame_activate_at(&mut page, &[0, 0], ".det .close");
        frame_activate_at(&mut page, &[0, 0], ".report-link");
        frame_until(
            &mut page,
            "Return to reading restores the report chapter",
            "location.hash === '#recommendation' && document.querySelector('#recommendation').checkVisibility()",
        );
        assert_eq!(page.eval("location.pathname"), json!(REPORT));
    }
}
