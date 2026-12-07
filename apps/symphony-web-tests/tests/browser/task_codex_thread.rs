//! The task page's separate Codex conversation, exercised with synthetic, ordered provider events.
//! The fixture intercepts only this API. No Codex process runs and no model receives a turn.

use super::{SHOWN, chrome::Chrome, components::key, open, site::Site};
use serde_json::json;

const BUTTON: &str = "[...document.querySelectorAll('.task-head button')].find(b=>b.textContent.includes('Codex thread'))";

fn fixture() -> Site {
    let site = super::site();
    let task = super::site::example_listing("in_progress")["tasks"][0].clone();
    let mut answer = json!({"task":task,"local":true,"sessions":{"fixture":{"handle":"fixture","pane":"t8","url":null}},"blocks":[],"children":[],"children_count":0});
    answer["task"]["slug"] = json!("w/a");
    answer["task"]["roles"] = json!([{"role":"executor","handle":"fixture","health":"live"}]);
    site.set_json("/api/task-page", &answer);
    site
}

const PROVIDER: &str = r#"(() => {
  const real = window.fetch;
  const response = (body, status = 200) => Response.json(body, {status});
  const e = (kind, text) => ({kind, text});
  let snapshot = {revision: 1, events: [], busy: false, pending: null};
  const state = window.provider = {calls: [], aborted: 0, failOpen: true, failSend: true};
  window.fetch = (url, init) => {
    if (!String(url).endsWith('/api/task-codex-thread')) return real(url, init);
    const b = JSON.parse(init.body);
    state.calls.push(b);
    if (b.slug !== 'w/a' || init.method !== 'POST') throw new Error('wrong task or method');
    if (b.action === 'open') {
      if (state.failOpen) { state.failOpen = false; return Promise.resolve(response({error:'Fixture service unavailable'}, 503)); }
      return Promise.resolve(response(snapshot));
    }
    if (b.action === 'watch') return new Promise((resolve, reject) => {
      const before = structuredClone(snapshot);
      state.olderWatch = () => resolve(response(before));
      state.denyWatch = () => resolve(response({error:"Thread access revoked"}, 403));
      init.signal.addEventListener('abort', () => { state.aborted++; reject(new DOMException('Closed','AbortError')); }, {once:true});
    });
    if (b.action === 'send') {
      if (state.failSend) {state.failSend = false; return Promise.reject(new Error('Fixture network failure'));}
      snapshot = {revision: 2, busy: true, events:[e('user',b.text),e('assistant','Checking the fixture.'),e('tool','Read sample.txt')],pending:{id:'opaque-7',text:'Working directory: /checkout/sample\ncat sample.txt'}};
      return Promise.resolve(response(snapshot));
    }
    if (b.action === 'approve' && b.request === 'opaque-7') {
      snapshot = {revision: 3, busy:false, pending:null, events:[...snapshot.events,e('status', b.allow ? 'Approved' : 'Declined'),e('assistant','Finished.')]};
      return Promise.resolve(response(snapshot));
    }
    throw new Error('Unexpected fixture action');
  };
})()"#;

fn shot(page: &mut Chrome, name: &str, selector: &str) {
    let Some(dir) = std::env::var_os("SYMPHONY_CODEX_THREAD_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    page.eval(&format!(
        "document.querySelector({}).scrollIntoView({{block:'center'}})",
        json!(selector)
    ));
    page.frames_with_fonts();
    std::fs::write(dir.join(format!("{name}.png")), page.screenshot()).unwrap();
}

fn open_task(page: &mut Chrome, site: &Site, width: u32) {
    if let Ok(scheme) = std::env::var("SYMPHONY_CODEX_THREAD_SCHEME") {
        assert!(matches!(scheme.as_str(), "light" | "dark"));
        page.scheme(&scheme);
    }
    open(page, site, "/task/w/a", width);
}

fn exercise(width: u32, allow: bool) {
    let site = fixture();
    let mut page = super::chrome().expect("Chrome is required for the task Codex thread");
    open_task(&mut page, &site, width);
    assert!(page.wait_for(
        &format!("Boolean({BUTTON}) && !!document.querySelector('[data-go=focus]')"),
        SHOWN
    ));
    assert_eq!(page.eval("performance.getEntriesByType('resource').filter(e=>e.name.includes('/task-codex-thread')).length"), json!(0));
    page.call("Profiler.enable", json!({}));
    page.call(
        "Profiler.startPreciseCoverage",
        json!({"callCount": true, "detailed": true}),
    );
    page.eval(PROVIDER);
    page.eval(&format!("{BUTTON}.focus()"));
    key(&mut page, "Enter", "Enter", 13);
    assert!(page.wait_for("document.querySelector('.codex-thread [role=alert]')?.textContent.includes('Fixture service unavailable')", SHOWN));
    assert_eq!(
        page.eval("document.activeElement.id"),
        json!("codex-thread-heading")
    );
    page.eval("document.querySelector('.codex-thread [role=alert] button').click()");
    assert!(page.wait_for(
        "!!document.querySelector('#codex-message') && !!provider.olderWatch",
        SHOWN
    ));
    assert_eq!(
        page.eval("document.activeElement.id"),
        json!("codex-thread-heading")
    );
    page.eval("const t=document.querySelector('#codex-message'); t.focus(); t.value='Inspect the fixture'; t.dispatchEvent(new Event('input',{bubbles:true}))");
    assert!(page.wait_for("!document.querySelector('.codex-send').disabled", SHOWN));
    page.eval("document.querySelector('.codex-send').click()");
    assert!(page.wait_for("document.querySelector('.codex-thread [role=alert]')?.textContent.includes('Fixture network failure')", SHOWN));
    assert_eq!(
        page.eval("document.querySelector('#codex-message').value"),
        json!("Inspect the fixture")
    );
    page.eval("document.querySelector('#codex-message').focus()");
    for phase in ["keyDown", "keyUp"] {
        page.call("Input.dispatchKeyEvent",json!({"type":phase,"key":"Enter","code":"Enter","windowsVirtualKeyCode":13,"modifiers":2}));
    }
    assert!(page.wait_for("!!document.querySelector('.codex-approval') && document.querySelector('#codex-message').value === ''", SHOWN));
    assert_eq!(page.eval("provider.calls.filter(c=>c.action==='send').map(c=>c.nonce).filter((n,i,a)=>n.length===32 && n===a[0]).length"), json!(2));
    page.eval("provider.olderWatch()");
    assert!(page.wait_for(
        "provider.calls.some(c=>c.action==='watch' && c.revision===2)",
        SHOWN
    ));
    assert_eq!(
        page.eval("Array.from(document.querySelectorAll('.codex-thread li'), e=>e.dataset.kind)"),
        json!(["user", "assistant", "tool"])
    );
    assert_eq!(
        page.eval("document.querySelector('.codex-approval p').textContent"),
        json!("Working directory: /checkout/sample\ncat sample.txt")
    );
    assert_eq!(
        page.eval("document.documentElement.scrollWidth <= innerWidth"),
        json!(true)
    );
    shot(
        &mut page,
        if allow { "desktop" } else { "phone" },
        ".codex-thread",
    );
    page.eval(&format!(
        "document.querySelectorAll('.codex-approval button')[{}].focus()",
        usize::from(allow)
    ));
    key(&mut page, "Enter", "Enter", 13);
    assert!(page.wait_for("!document.querySelector('.codex-approval') && document.querySelector('.codex-thread li:last-child div')?.textContent === 'Finished.'", SHOWN));
    assert_eq!(
        page.eval("provider.calls.filter(c=>c.action==='approve')"),
        json!([{"action":"approve","slug":"w/a","request":"opaque-7","allow":allow}])
    );
    assert_eq!(
        page.eval("document.activeElement.id"),
        json!("codex-message")
    );
    page.eval(&format!("{BUTTON}.focus()"));
    key(&mut page, "Enter", "Enter", 13);
    assert!(page.wait_for(
        "!document.querySelector('.codex-thread') && provider.aborted > 0",
        SHOWN
    ));
    assert_eq!(
        page.eval("document.activeElement.textContent"),
        json!("Open Codex thread")
    );
    assert_eq!(
        page.eval("Boolean(document.querySelector('[data-go=focus]'))"),
        json!(true)
    );
    key(&mut page, "Enter", "Enter", 13);
    assert!(page.wait_for(
        "document.querySelector('.codex-thread li:last-child div')?.textContent === 'Finished.'",
        SHOWN
    ));
    page.eval("provider.denyWatch()");
    assert!(page.wait_for("document.querySelector('.codex-thread [role=alert]')?.textContent.includes('Thread access revoked') && !document.querySelector('.codex-thread [role=log]') && !document.querySelector('#codex-message')", SHOWN));
    let coverage = page.call("Profiler.takePreciseCoverage", json!({}));
    let script = coverage["result"]
        .as_array()
        .unwrap()
        .iter()
        .find(|script| {
            script["url"]
                .as_str()
                .is_some_and(|url| url.contains("/task-codex-thread-"))
        })
        .expect("the opted-in interaction loaded the Codex thread module");
    let functions = script["functions"].as_array().unwrap();
    let ran = functions
        .iter()
        .filter(|function| function["ranges"][0]["count"].as_u64().unwrap() > 0)
        .count();
    eprintln!(
        "Codex thread at {width}px: {ran}/{} JavaScript functions executed in Chrome",
        functions.len()
    );
}

/// Also usable against the previous distribution to capture the same role area.
#[test]
fn pictures_of_the_task_role_row_when_a_folder_is_named() {
    if std::env::var_os("SYMPHONY_CODEX_THREAD_SHOTS").is_none() {
        return;
    }
    let site = fixture();
    for (width, name) in [(1440, "roles-desktop"), (390, "roles-phone")] {
        let mut page = super::chrome().expect("Chrome for the requested task pictures");
        open_task(&mut page, &site, width);
        assert!(page.wait_for("!!document.querySelector('[data-go=focus]')", SHOWN));
        shot(&mut page, name, ".task-head");
    }
}

#[test]
fn desktop_thread_retries_the_same_turn_and_approves_the_displayed_request() {
    exercise(1440, true);
}

#[test]
fn phone_thread_keeps_terminal_access_and_denies_the_displayed_request() {
    exercise(390, false);
}
