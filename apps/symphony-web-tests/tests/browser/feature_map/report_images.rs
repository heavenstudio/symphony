//! The client decision's real captures and proposed UI at both widths, including file:// offline.
use super::super::{chrome, components::key};
use super::{SCREENS, activate, map_site};
use serde_json::json;
use std::path::Path;

const REPORT: &str = "/docs/product/analysis/merge-evaluation/presentation.html";

fn gallery_ready(page: &mut super::Chrome) {
    // Native lazy media is loaded by the reader's actual scroll, not a fixed wait.
    let count = page.eval("document.querySelectorAll('.client-capture img').length");
    assert_eq!(count, 12);
    for index in 0..12 {
        page.eval(&format!("document.querySelectorAll('.client-capture img')[{index}].scrollIntoView({{block:'center'}})"));
        page.until("the real gallery image decoded", &format!("(() => {{const image=document.querySelectorAll('.client-capture img')[{index}]; return image.complete && image.naturalWidth>0;}})()"));
    }
    assert_eq!(
        page.eval("document.documentElement.scrollWidth <= innerWidth"),
        true
    );
    assert_eq!(
        page.eval("document.querySelector('#client-image-error').hidden"),
        true
    );
}

fn design_and_picture(page: &mut super::Chrome, phone: bool) {
    page.eval("location.hash='client?part=client-design'");
    page.until("the design section in the current chapter", "document.querySelector('#client').checkVisibility() && location.hash.includes('part=client-design')");
    if phone {
        // scrollIntoView rounds its offset; compare the nearest CSS pixel, not its subpixel remainder.
        page.until("the phone design is first and occupies the narrow viewport", "(() => { const phone=document.querySelector('.phone-proposal').getBoundingClientRect(); const wide=document.querySelector('.wide-proposal').getBoundingClientRect(); return Math.round(phone.top)===0 && phone.top<wide.top && document.activeElement.id==='client-phone-design'; })()");
        assert_eq!(
            page.eval(
                "(() => {const image=document.querySelector('.phone-proposal img');return Math.round(image.getBoundingClientRect().width) === image.parentElement.clientWidth;})()"
            ),
            true
        );
    }
    let selector = ".wide-proposal a[data-report-image]";
    activate(page, selector);
    page.until("the full-size design opens with close focused", "document.querySelector('#client-picture').open && document.querySelector('#client-picture img').naturalWidth>0 && document.activeElement.id==='close-client-picture'");
    activate(page, "#client-picture-scale");
    page.eval("document.querySelector('#client-picture .picture-window').focus()");
    key(page, "ArrowRight", "ArrowRight", 39);
    assert_eq!(page.eval("location.hash"), "#client?part=client-design");
    assert_eq!(
        page.eval("document.querySelector('#client-picture [data-original]') !== null"),
        true
    );
    assert_eq!(
        page.eval("document.querySelector('#client-picture img').getBoundingClientRect().width"),
        1280
    );
    key(page, "Escape", "Escape", 27);
    page.until("Escape returns focus to the original design link", "!document.querySelector('#client-picture').open && document.activeElement.matches('.wide-proposal a[data-report-image]')");
    if phone {
        page.eval("location.hash='client?part=client-screens'");
        page.until("the real desktop capture is pannable after its image loads", "(() => { const view=document.querySelector('[data-evidence=authentic] .capture-window'); return view.scrollWidth>view.clientWidth && view.scrollLeft>0; })()");
        page.eval("document.querySelector('[data-evidence=authentic] .capture-window').focus()");
        key(page, "ArrowRight", "ArrowRight", 39);
        assert_eq!(page.eval("location.hash"), "#client?part=client-screens");
    }
    page.eval("document.querySelector('.client-table').focus()");
    key(page, "ArrowRight", "ArrowRight", 39);
    assert_eq!(page.eval("location.hash.startsWith('#client')"), true);
    // The chapter and the existing source-dialog affordance remain usable after a picture.
    activate(page, "#client .reading a");
}

#[test]
fn client_gallery_and_design_work_offline_from_file_with_original_size_and_focus_return() {
    let Some(mut page) = chrome() else { return };
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/product/analysis/merge-evaluation/merge-evaluation.html")
        .canonicalize()
        .unwrap();
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.call("Network.enable", json!({}));
        page.call(
            "Network.emulateNetworkConditions",
            json!({"offline":true,"latency":0,"downloadThroughput":0,"uploadThroughput":0}),
        );
        page.open(&format!("file://{}#client", file.display()));
        gallery_ready(&mut page);
        assert_eq!(page.eval("[...document.querySelectorAll('[data-report-image]')].every(e => (e.src || e.href).startsWith('data:image/'))"), true);
        design_and_picture(&mut page, phone);
        page.until("the optional online source opens in the retained source dialog", "document.querySelector('#source').open && document.querySelector('#source-detail').textContent.includes('Pending: A')");
        assert_eq!(page.eval("document.querySelector('#source-address').value.includes('merge-client.md#the-choice')"), true);
        page.eval("document.querySelector('#source').close()");
        assert!(
            page.requests()
                .iter()
                .all(|request| !request.url.starts_with("http")),
            "offline edition attempted network access"
        );
    }
}

#[test]
fn hosted_client_gallery_uses_authentic_assets_and_phone_first_design() {
    let Some(mut page) = chrome() else { return };
    let site = map_site();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let report_dir = root.join("docs/product/analysis/merge-evaluation");
    let report = std::fs::read_to_string(report_dir.join("presentation.html")).unwrap();
    for tag in report.split("data-report-image ").skip(1) {
        let Some(path) = tag
            .strip_prefix("src=\"")
            .or_else(|| tag.strip_prefix("href=\""))
        else {
            continue;
        };
        let path = path.split('"').next().unwrap();
        let file = report_dir.join(path).canonicalize().unwrap();
        let route = format!("/{}", file.strip_prefix(&root).unwrap().display());
        let mime = if path.ends_with(".svg") {
            "image/svg+xml"
        } else if path.ends_with(".png") {
            "image/png"
        } else {
            "image/webp"
        };
        site.set_file(&route, std::fs::read(file).unwrap(), mime);
    }
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url(&format!("{REPORT}?raw#client")));
        gallery_ready(&mut page);
        design_and_picture(&mut page, phone);
        // Top-level hosted source links use ordinary native-document navigation.
        page.until(
            "the hosted source is an ordinary native link",
            "location.pathname.endsWith('merge-client.md')",
        );
    }
}

#[test]
fn native_client_study_renders_real_images_and_proposed_phone_at_narrow_width() {
    let Some(mut page) = chrome() else { return };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let route = "docs/engineering/analysis/merge-client.md";
    let text = std::fs::read_to_string(root.join(route)).unwrap();
    let site =
        super::super::restored::Native::start_committed(None, "main", &[(route, &text)], None);
    // The real renderer serves local captures from this private repository, never the live board.
    let current = text.split("## Jobs and navigation").next().unwrap();
    for image in current.split("![").skip(1) {
        let path = image.split_once("](").unwrap().1.split(')').next().unwrap();
        let relative = Path::new(route).parent().unwrap().join(path);
        let source = root.join(&relative).canonicalize().unwrap();
        let source_root = root.canonicalize().unwrap();
        let destination = site.root().join(source.strip_prefix(source_root).unwrap());
        std::fs::create_dir_all(destination.parent().unwrap()).unwrap();
        std::fs::copy(source, destination).unwrap();
    }
    page.viewport(390, 844, true);
    page.open(&site.url(&format!("/{route}#proposed-first-workflow")));
    page.until(
        "the proposed phone design is mounted as a native document picture",
        "document.querySelector('img[alt^=\"Proposed unimplemented phone\"]') !== null",
    );
    page.eval("document.querySelector('img[alt^=\"Proposed unimplemented phone\"]').scrollIntoView({block:'center'})");
    page.until("the actual native phone picture decoded", "(() => {const image=document.querySelector('img[alt^=\"Proposed unimplemented phone\"]');return image.complete && image.naturalWidth===390 && image.getBoundingClientRect().width>=300;})()");
    assert_eq!(
        page.eval("document.documentElement.scrollWidth <= innerWidth"),
        true
    );
    page.eval("location.hash='authentic-screens-by-job'");
    page.until(
        "the authentic Symphony picture mounted",
        "document.querySelector('img[alt^=\"Authentic Symphony task\"]') !== null",
    );
    page.eval("document.querySelector('img[alt^=\"Authentic Symphony task\"]').scrollIntoView({block:'center'})");
    page.until("the authentic capture is visible in the native phone reader", "(() => {const image=document.querySelector('img[alt^=\"Authentic Symphony task\"]');return image.complete && image.naturalWidth===1440;})()");
}

#[test]
fn embedded_fullscreen_report_closes_only_its_picture_on_first_escape() {
    use super::sandbox::{frame_activate, frame_eval, frame_until};

    let Some(mut page) = chrome() else { return };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let route = "docs/product/analysis/merge-evaluation/presentation.html";
    let report = std::fs::read_to_string(root.join(route)).unwrap();
    let site = super::super::restored::Native::start_committed(
        None,
        "main",
        &[
            (
                "docs/READER.md",
                "# Client report\n\n[Read client report](product/analysis/merge-evaluation/presentation.html#client \"symphony-interactive\")",
            ),
            (route, &report),
        ],
        None,
    );
    for tag in report.split("data-report-image ").skip(1) {
        let Some(path) = tag.strip_prefix("src=\"") else {
            continue;
        };
        let path = path.split('"').next().unwrap();
        let source = root
            .join(route)
            .parent()
            .unwrap()
            .join(path)
            .canonicalize()
            .unwrap();
        let destination = site.root().join(source.strip_prefix(&root).unwrap());
        std::fs::create_dir_all(destination.parent().unwrap()).unwrap();
        std::fs::copy(source, destination).unwrap();
    }
    for (width, height, phone) in SCREENS {
        page.fresh_context();
        page.viewport(width, height, phone);
        page.open(&site.url("/docs/READER.md"));
        page.until("the real Markdown reader embeds the report", "document.querySelector('.interactive-view iframe')?.getAttribute('sandbox') === 'allow-scripts'");
        frame_until(
            &mut page,
            "the embedded report opens its client chapter",
            "document.querySelector('#client')?.checkVisibility() === true",
        );
        page.eval(r#"window.reportFrame = document.querySelector('.interactive-view iframe').contentWindow;
            addEventListener('message', event => {
                if (event.source !== window.reportFrame) return;
                if (event.data?.type === 'symphony:exit-fullscreen') window.exitMessages++;
                if (event.data?.type === 'report-test:escape-observed') window.escapeObserved = true;
            });"#);
        for opener in [
            ".wide-proposal a[data-report-image]",
            "#client a[data-report-image][href$='symphony-task-roles-dark.webp']",
        ] {
            page.eval("window.exitMessages = 0; window.escapeObserved = false");
            activate(&mut page, ".interactive-view-tools button");
            page.until(
                "the actual host expansion fills the viewport",
                r#"(() => {
                const panel = document.querySelector('.interactive-view[data-expanded="true"]');
                if (!panel) return false;
                const box = panel.querySelector('iframe').getBoundingClientRect();
                return Math.round(box.left) === 0 && Math.round(box.top) === 0 &&
                    Math.round(box.width) === innerWidth && Math.round(box.height) === innerHeight;
            })()"#,
            );
            frame_activate(&mut page, opener);
            frame_until(
                &mut page,
                "the picture opens inside the expanded report",
                "document.querySelector('#client-picture:modal img')?.naturalWidth > 0 && document.activeElement.id === 'close-client-picture'",
            );
            let reading = frame_eval(&mut page, "location.hash");
            key(&mut page, "Escape", "Escape", 27);
            frame_until(
                &mut page,
                "first Escape closes only the picture and restores its own opener",
                &format!(
                    "!document.querySelector('#client-picture').open && document.activeElement.matches({opener:?})"
                ),
            );
            // This frame's later message follows any fullscreen-exit message from the key, so
            // the parent has observed the whole key handler before its state is asserted.
            frame_eval(
                &mut page,
                "parent.postMessage({type:'report-test:escape-observed'}, '*')",
            );
            page.until(
                "the parent observed the picture Escape",
                "window.escapeObserved === true",
            );
            assert_eq!(page.eval("window.exitMessages"), 0);
            assert_eq!(page.eval("document.querySelector('.interactive-view-tools button').getAttribute('aria-expanded')"), "true");
            assert_eq!(
                page.eval(
                    "document.activeElement === document.querySelector('.interactive-view iframe')"
                ),
                true
            );
            assert_eq!(frame_eval(&mut page, "location.hash"), reading);
            key(&mut page, "Escape", "Escape", 27);
            page.until("a later Escape exits the report and restores the outer expand control", "!document.querySelector('.interactive-view').hasAttribute('data-expanded') && document.fullscreenElement === null && document.activeElement === document.querySelector('.interactive-view-tools button') && document.activeElement.getAttribute('aria-expanded') === 'false'");
            assert_eq!(page.eval("window.exitMessages"), 1);
            assert_eq!(page.eval("document.querySelector('.interactive-view iframe').contentWindow === window.reportFrame"), true);
            assert_eq!(frame_eval(&mut page, "location.hash"), reading);
        }
    }
}
