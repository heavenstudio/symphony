//! The budget rows' wait for a page's requests ([`super::completed_requests`]) ends once each one
//! [`settled`]. A read the page gives up and makes again settles at once, with its repeat
//! answered: the board's held tasks do that when the feed says they moved mid-read
//! (apps/symphony-web/src/board-held.tsx). A read the network failed keeps the wait going. A
//! read given up before its answer costs the budget nothing.
use super::{
    STALL, chrome, chrome::Chrome, chrome::Request, completed_within, needed_bytes, settled, site,
};
use serde_json::json;
use std::time::Duration;

/// The read the page gives up and makes again.
const READ: &str = "/api/read-made-again";
/// The page that makes it, which the stand-in serves as a file.
const PAGE: &str = "/read-made-again.html";

/// Reads [`READ`] as it loads. `again()` gives that read up, makes it again and returns the
/// repeat's answer. Its icon is inline, so these reads and the document are its only requests.
const SCRIPT: &str = r#"<!doctype html>
<html><head><meta charset="utf-8"><link rel="icon" href="data:,"></head><body><script>
const first = new AbortController();
fetch('/api/read-made-again', {signal: first.signal}).catch(() => {});
window.again = async () => {
  first.abort();
  return (await fetch('/api/read-made-again')).json();
};
</script></body></html>"#;

/// The new row's backstop: none, so the wait looks exactly once. Every request has ended in the
/// driver's record before the wait starts, so that one look decides. A wait that cannot settle a
/// given-up read fails right away instead of after [`STALL`].
const AT_ONCE: Duration = Duration::ZERO;

#[test]
fn a_request_settles_finished_given_up_held_open_or_a_picture_and_never_failed_by_the_network() {
    let request = |kind: &str| Request {
        kind: kind.into(),
        ..Default::default()
    };
    let failed = |kind: &str, error: &str, canceled: bool| Request {
        failed: Some(error.into()),
        canceled,
        ..request(kind)
    };
    let cases = [
        (request("Fetch"), false, "a read in flight"),
        (request("Document"), false, "a document in flight"),
        (
            Request {
                finished: true,
                ..request("Fetch")
            },
            true,
            "a read answered",
        ),
        (
            Request {
                finished: true,
                status: 404,
                ..request("Fetch")
            },
            true,
            "a read answered with an error",
        ),
        (
            failed("Fetch", "net::ERR_ABORTED", true),
            true,
            "a read the page aborted",
        ),
        (
            failed("Document", "frame removed", true),
            true,
            "a frame's document the driver counts as given up",
        ),
        (
            failed("Fetch", "net::ERR_CONNECTION_REFUSED", false),
            false,
            "a read the network refused",
        ),
        (
            failed("Stylesheet", "net::ERR_CONNECTION_RESET", false),
            false,
            "a style the network cut off",
        ),
        (request("EventSource"), true, "an event stream held open"),
        (request(chrome::WEB_SOCKET), true, "a WebSocket held open"),
        (request("Image"), true, "a picture in flight"),
    ];
    for (request, expected, what) in cases {
        assert_eq!(settled(&request), expected, "{what}: {request:#?}");
    }
}

#[test]
fn a_read_the_page_gives_up_and_makes_again_settles_the_wait_at_once_and_costs_nothing() {
    let site = site();
    site.set_file(PAGE, SCRIPT.into(), "text/html");
    site.set_json(READ, &json!({"read": "again"}));
    site.hold_next(READ);
    let Some(mut chrome) = chrome() else { return };
    chrome.open(&site.url(PAGE));
    test_time::until_true("the first read held at the stand-in", STALL, || {
        site.requests().iter().any(|path| path == READ)
    })
    .unwrap_or_else(|stall| panic!("{stall}: {:?}", site.requests()));
    assert_eq!(chrome.eval("again()"), json!({"read": "again"}));
    let reads = test_time::until("both reads ended in the driver's record", STALL, || {
        let reads = reads(&mut chrome);
        let ended = reads
            .iter()
            .all(|read| read.finished || read.failed.is_some());
        (reads.len() == 2 && ended).then_some(reads)
    })
    .unwrap_or_else(|stall| panic!("{stall}: {:#?}", reads(&mut chrome)));
    // The first read stays held until the page has given it up, so no byte of its answer is sent.
    site.release_held();
    let (given_up, repeat) = (&reads[0], &reads[1]);
    assert!(
        given_up.canceled && !given_up.finished && given_up.status == 0 && given_up.bytes == 0.0,
        "the page gave the first read up before any answer: {given_up:#?}"
    );
    assert!(
        repeat.finished && repeat.status == 200 && repeat.bytes > 0.0,
        "the repeat was answered: {repeat:#?}"
    );
    let requests = completed_within(&mut chrome, AT_ONCE);
    assert_eq!(
        requests
            .iter()
            .map(|request| path(&request.url))
            .collect::<Vec<_>>(),
        [PAGE, READ, READ],
        "{requests:#?}"
    );
    let answered: Vec<Request> = requests
        .iter()
        .filter(|request| !request.canceled)
        .cloned()
        .collect();
    assert_eq!(
        needed_bytes(&requests),
        needed_bytes(&answered),
        "a read given up before its answer adds no bytes to the budget"
    );
}

/// The reads of [`READ`] the driver recorded since the page was opened, in the order made.
fn reads(chrome: &mut Chrome) -> Vec<Request> {
    chrome
        .requests()
        .into_iter()
        .filter(|request| path(&request.url) == READ)
        .collect()
}

/// The path of `url`, after its origin.
fn path(url: &str) -> &str {
    url.split_once("://")
        .and_then(|(_, rest)| rest.find('/').map(|at| &rest[at..]))
        .unwrap_or(url)
}
