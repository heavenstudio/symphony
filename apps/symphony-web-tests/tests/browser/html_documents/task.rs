//! The task kind renders the same wire media as the Docs kind. A first visit to a task brief
//! must lay out interactive media with the task's own sheets and the deferred media modules.
use super::super::{chrome, look_parity, site};
use serde_json::json;

#[test]
fn a_cold_task_brief_sizes_its_opaque_frames_and_restores_focus_without_docs_styles() {
    let Some(mut page) = chrome() else { return };
    let site = site();
    let responses = look_parity::responses();
    for path in ["/api/task-history", "/api/asks"] {
        site.set_json(path, &responses[path]);
    }
    let mut task = responses["/api/task-page"].clone();
    task["blocks"] = json!([
        {"type":"media","media":{"kind":"feature","src":"/docs/chart.html#v=card&f=run","label":"Run chart","status":"Available"}},
        {"type":"media","media":{"kind":"interactive","src":"/docs/chart.html","label":"Explore chart"}}
    ]);
    site.set_json("/api/task-page", &task);
    site.set_html_page(
        "/docs/chart.html",
        "<title>Chart</title><button>Explore</button>",
    );
    for (width, height, mobile) in [(390, 844, true), (1440, 900, false)] {
        page.fresh_context();
        page.save_data();
        page.viewport(width, height, mobile);
        page.open(&site.url("/task/visual/in-progress"));
        page.until("the task brief renders its inline controls", "!!document.querySelector('main .interactive-view-tools button') && !!document.querySelector('main .feature-card')");
        let inline = page.eval(
            r#"(() => {
            const card = document.querySelector('main .feature-card');
            const frame = document.querySelector('main .interactive-view iframe');
            const box = frame.getBoundingClientRect();
            return [getComputedStyle(card).display, card.offsetHeight >= 44,
                box.width > 240, box.width >= frame.parentElement.clientWidth - 1,
                box.height > innerHeight * 0.65, frame.getAttribute('sandbox')];
        })()"#,
        );
        assert_eq!(
            inline,
            json!(["flex", true, true, true, true, "allow-scripts"]),
            "inline at {width}px"
        );
        // An embedded host can disallow both top-layer APIs; the fallback still fills the window.
        page.eval("HTMLElement.prototype.requestFullscreen = () => Promise.reject(new Error('restricted')); HTMLElement.prototype.showPopover = undefined; document.querySelector('.interactive-view-tools button').click()");
        page.until("the task's expanded frame uses both viewport dimensions",r#"(() => {
          const frame = document.querySelector('.interactive-view[data-expanded="true"] iframe');
          if (!frame) return false;
          const r = frame.getBoundingClientRect();
          return Math.abs(r.left)<1 && Math.abs(r.top)<1 && Math.abs(r.width-innerWidth)<1 && Math.abs(r.height-innerHeight)<1;
        })()"#);
        page.eval("document.querySelector('.interactive-view-tools button').click()");
        page.until(
            "the task's expansion control regains focus",
            "document.activeElement.textContent==='Expand to full screen'",
        );
        page.eval(
            "document.querySelector('.feature-card').focus(); document.activeElement.click()",
        );
        page.until(
            "the task brief opens its feature modal",
            "!!document.querySelector('.feature-dialog:modal iframe')",
        );
        let modal=page.eval(r#"(() => {
          const dialog=document.querySelector('.feature-dialog');
          const frame=dialog.querySelector('iframe');
          const box=dialog.getBoundingClientRect();
          document.querySelector('.feature-card').focus();
          return [getComputedStyle(dialog).display,box.width<=innerWidth,box.height<=innerHeight,
                  frame.clientWidth > Math.min(320,innerWidth*0.8), frame.clientHeight > innerHeight*0.62,
                  document.activeElement.matches('.feature-dialog-close'),frame.getAttribute('sandbox')];
        })()"#);
        assert_eq!(
            modal,
            json!(["grid", true, true, true, true, true, "allow-scripts"]),
            "dialog at {width}px"
        );
        for event in ["keyDown", "keyUp"] {
            page.call(
                "Input.dispatchKeyEvent",
                json!({"type":event,"key":"Escape","code":"Escape","windowsVirtualKeyCode":27}),
            );
        }
        page.until("Escape returns to the feature in the task brief","!document.querySelector('.feature-dialog') && document.activeElement.matches('.feature-card')");
        assert_eq!(page.eval(r#"performance.getEntriesByType('resource').some(entry => /\/assets\/docs-[a-f0-9]+\.css$/.test(new URL(entry.name).pathname))"#),json!(false));
    }
}
