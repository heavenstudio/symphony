//! A private project's Markdown with interactive HTML and feature links, read through the native
//! document route. These checks include the browser's top layer, focus and opaque frame boundary.
use super::{Native, chrome, json};

/// The host expands an interactive link without replacing its browsing context. The same button
/// exits native fullscreen or the viewport fallback and receives focus after Escape.
#[test]
fn an_interactive_markdown_view_uses_the_whole_viewport_and_keeps_its_frame() {
    let Some(mut page) = chrome() else { return };
    let site = Native::start_committed(
        None,
        "main",
        &[
            (
                "docs/READER.md",
                "# Reader\n\n[Explore the chart](chart.html \"symphony-interactive\")",
            ),
            (
                "docs/chart.html",
                r#"<title>Chart</title><button>Choose a feature</button><script>
          const token = Math.random();
          addEventListener('message', e => {
            if (e.source === parent && e.data?.type === 'symphony:fullscreen') {
              parent.postMessage({chart: token, expanded: e.data.expanded}, '*');
            }
          });</script>"#,
            ),
        ],
        None,
    );
    page.call("Page.addScriptToEvaluateOnNewDocument", json!({"source":
        "addEventListener('message', e => { if (e.origin === 'null' && e.data?.chart) window.chartState = e.data; });"
    }));
    for (width, height, mobile) in [(1440, 900, false), (390, 844, true)] {
        page.viewport(width, height, mobile);
        page.open(&site.url("/docs/READER.md"));
        page.until(
            "the interactive chart has loaded",
            "typeof window.chartState?.chart === 'number'",
        );
        if mobile {
            // A mobile webview can deny both native fullscreen and the browser's popover layer.
            page.eval("HTMLElement.prototype.requestFullscreen = () => Promise.reject(new Error('restricted')); HTMLElement.prototype.showPopover = undefined");
        }
        let token = page.eval("window.chartState.chart");
        let inline = page.eval(
            r#"(() => {
            const box = document.querySelector('.interactive-view');
            const frame = box.querySelector('iframe');
            const bounds = frame.getBoundingClientRect();
            return [bounds.width >= box.clientWidth - 1, bounds.height > innerHeight * 0.65,
                    frame.getAttribute('sandbox')];
        })()"#,
        );
        assert_eq!(inline, json!([true, true, "allow-scripts"]), "{width}");
        let point = page.eval(
            r#"(() => {
            const button = document.querySelector('.interactive-view-tools button');
            button.scrollIntoView({block: 'center'});
            const bounds = button.getBoundingClientRect();
            return [bounds.left + bounds.width/2, bounds.top + bounds.height/2];
        })()"#,
        );
        for event in ["mousePressed", "mouseReleased"] {
            page.call(
                "Input.dispatchMouseEvent",
                json!({"type":event,"x":point[0],"y":point[1],"button":"left","clickCount":1}),
            );
        }
        page.until(
            "the selected chart reports expansion",
            "window.chartState.expanded === true",
        );
        page.until("the iframe covers the viewport in both dimensions", r#"(() => {
            const bounds = document.querySelector('.interactive-view iframe').getBoundingClientRect();
            return Math.abs(bounds.left) < 1 && Math.abs(bounds.top) < 1 &&
                   Math.abs(bounds.width - innerWidth) < 1 && Math.abs(bounds.height - innerHeight) < 1;
        })()"#);
        assert_eq!(
            page.eval("document.fullscreenElement === document.querySelector('.interactive-view')"),
            json!(!mobile),
            "{width}"
        );
        assert_eq!(
            page.eval("document.querySelector('.interactive-view-tools button').textContent"),
            "Exit full screen"
        );
        for event in ["keyDown", "keyUp"] {
            page.call(
                "Input.dispatchKeyEvent",
                json!({"type":event, "key":"Escape", "code":"Escape", "windowsVirtualKeyCode":27}),
            );
        }
        page.until("Escape returns focus to the chart's expand button", "window.chartState.expanded === false && document.querySelector('.interactive-view-tools button')===document.activeElement && document.activeElement.textContent==='Expand to full screen'");
        assert_eq!(
            page.eval("window.chartState.chart"),
            token,
            "{width}: the iframe reloaded"
        );
    }
}

/// A feature summary can be repeated throughout a document. Only the chosen detail runs a
/// script; its containing dialog owns the shortcuts, clipboard and focus in the native reader.
#[test]
fn markdown_feature_cards_open_one_modal_share_the_selection_and_return_focus() {
    let Some(mut page) = chrome() else { return };
    let site = Native::start_committed(
        None,
        "main",
        &[
            (
                "docs/READER.md",
                "# Reader\n\n[First](chart.html#v=card&f=a \"symphony-feature\")\n\n[Second](chart.html?raw#v=card&f=t%3Ab \"symphony-feature\")",
            ),
            (
                "docs/chart.cards.json",
                r#"{"a":{"title":"Run","status":"Available"},"t:b":{"title":"Line [comments]","status":"Review pending"}}"#,
            ),
            (
                "docs/chart.html",
                r#"<title>Feature detail</title><script>
        const instance = Math.random();
        function announce() {
          parent.postMessage({featureLocation: location.hash, instance}, '*');
          const id = new URLSearchParams(location.hash.slice(1)).get('f');
          parent.postMessage({type:'symphony:feature-selected', id, title:'Discard this title', url:'https://example.org'}, '*');
        }
        addEventListener('hashchange', announce);
        addEventListener('message', event => {
          if (event.source !== parent) return;
          if (event.data === 'related') location.hash = 'v=card&f=a';
          if (event.data === 'back') history.back();
          if (event.data === 'press-escape') parent.postMessage({type:'symphony:close-feature'}, '*');
        });
        announce();
        </script>"#,
            ),
        ],
        None,
    );
    page.call("Page.addScriptToEvaluateOnNewDocument",json!({"source":
        "addEventListener('message',e=>{if(e.origin==='null' && e.data?.featureLocation) {window.featureLocation=e.data.featureLocation;window.instance=e.data.instance;}});"
    }));
    page.viewport(390, 844, true);
    page.open(&site.url("/docs/READER.md"));
    page.until(
        "both native feature cards are visible",
        "document.querySelectorAll('.feature-card').length===2",
    );
    assert_eq!(
        page.eval("[...document.querySelectorAll('.feature-card')].map(b=>b.textContent)"),
        json!(["RunAvailable", "Line [comments]Review pending"])
    );
    assert_eq!(
        page.eval("document.querySelectorAll('iframe,.feature-dialog').length"),
        json!(0)
    );
    let modal_code = "performance.getEntriesByType('resource').some(read => new URL(read.name).pathname.includes('/assets/feature-detail-'))";
    assert_eq!(
        page.eval(modal_code),
        json!(false),
        "summaries do not fetch the modal code"
    );
    page.eval(
        "document.querySelectorAll('.feature-card')[1].focus();document.activeElement.click()",
    );
    page.until("the chosen viewer opened in a modal", "document.querySelector('dialog.feature-dialog:modal') && window.featureLocation==='#v=card&f=t%3Ab'");
    assert_eq!(
        page.eval(modal_code),
        json!(true),
        "the first press loads the modal code"
    );
    let modal = page.eval(
        r#"(() => {
        const dialog = document.querySelector('.feature-dialog');
        const frame = dialog.querySelector('iframe');
        const bounds = dialog.getBoundingClientRect();
        // A modal dialog makes the rest of the document inert.
        document.querySelector('.feature-card').focus();
        return [dialog.querySelector('h2').textContent, frame.getAttribute('sandbox'),
                document.activeElement.matches('.feature-dialog-close'), bounds.width <= innerWidth,
                bounds.height <= innerHeight, frame.clientWidth > 320, frame.clientHeight > 400];
    })()"#,
    );
    assert_eq!(
        modal,
        json!([
            "Line [comments]",
            "allow-scripts",
            true,
            true,
            true,
            true,
            true
        ])
    );
    page.eval(
        r#"Object.defineProperty(navigator, 'clipboard', {
        configurable: true, value: {writeText: async text => {window.copied = text;}}
    });
    document.querySelector('.feature-dialog-share button').click()"#,
    );
    page.until(
        "the link can be shared",
        "document.querySelector('.feature-dialog [role=status]').textContent==='Link copied'",
    );
    assert_eq!(
        page.eval("window.copied"),
        json!(site.url("/docs/chart.html#v=card&f=t%3Ab"))
    );
    page.eval("document.querySelectorAll('.feature-dialog-share button')[1].click()");
    page.until(
        "the copied Markdown identifies the same record",
        "document.querySelector('.feature-dialog [role=status]').textContent==='Markdown copied'",
    );
    assert_eq!(
        page.eval("window.copied"),
        json!(r#"[Line \[comments\]](</docs/chart.html#v=card&f=t%3Ab> "symphony-feature")"#)
    );
    let instance = page.eval("window.instance");
    page.eval(
        "document.querySelector('.feature-dialog iframe').contentWindow.postMessage('related','*')",
    );
    page.until("the host follows the related feature using its catalog title",
        "window.featureLocation === '#v=card&f=a' && document.querySelector('.feature-dialog h2').textContent === 'Run'");
    for (button, expected) in [
        (0, site.url("/docs/chart.html#v=card&f=a")),
        (
            1,
            r#"[Run](</docs/chart.html#v=card&f=a> "symphony-feature")"#.into(),
        ),
    ] {
        page.eval(&format!(
            "document.querySelectorAll('.feature-dialog-share button')[{button}].click()"
        ));
        page.until(
            "the host copies the related feature",
            &format!("window.copied === {}", json!(expected)),
        );
    }
    page.eval(
        "document.querySelector('.feature-dialog iframe').contentWindow.postMessage('back','*')",
    );
    page.until("Back restores the prior feature in the host title",
        "window.featureLocation === '#v=card&f=t%3Ab' && document.querySelector('.feature-dialog h2').textContent === 'Line [comments]'");
    page.eval("document.querySelector('.feature-dialog-share button').click()");
    page.until(
        "copy follows Back",
        &format!(
            "window.copied === {}",
            json!(site.url("/docs/chart.html#v=card&f=t%3Ab"))
        ),
    );
    assert_eq!(
        page.eval("window.instance"),
        instance,
        "navigation retained the same frame"
    );
    page.eval("navigator.clipboard.writeText=async()=>{throw new Error('restricted')};document.querySelector('.feature-dialog-share button').click()");
    page.until("copy remains possible when the clipboard is unavailable","document.activeElement.matches('.feature-dialog input[readonly]') && document.activeElement.selectionEnd===document.activeElement.value.length");
    page.eval("document.querySelector('.feature-dialog iframe').contentWindow.postMessage('press-escape','*')");
    page.until("the viewer's Escape closes the modal and restores its own button","!document.querySelector('.feature-dialog,iframe') && document.activeElement===document.querySelectorAll('.feature-card')[1]");
    page.eval("document.querySelector('.feature-card').click()");
    page.until(
        "the other card opens independently",
        "document.querySelector('.feature-dialog:modal') && window.featureLocation==='#v=card&f=a'",
    );
    for event in ["keyDown", "keyUp"] {
        page.call(
            "Input.dispatchKeyEvent",
            json!({"type":event,"key":"Escape","code":"Escape","windowsVirtualKeyCode":27}),
        );
    }
    page.until("native Escape returns to the first card","!document.querySelector('.feature-dialog') && document.activeElement===document.querySelector('.feature-card')");
}
